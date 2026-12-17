//! Conversa com o servidor de alertas: registra o PC, liga o Telegram, manda sinal e eventos.
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::VecDeque;
use std::path::Path;

pub const SERVIDOR: &str = match option_env!("MU_MACRO_SERVIDOR") {
    Some(u) => u,
    None => "COLOQUE_O_ENDERECO_DO_SERVIDOR",
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Credenciais {
    pub id: String,
    pub chave: String,
}

impl Credenciais {
    pub fn ler(caminho: &Path) -> Option<Credenciais> {
        serde_json::from_str(&std::fs::read_to_string(caminho).ok()?).ok()
    }
    pub fn gravar(&self, caminho: &Path) -> std::io::Result<()> {
        if let Some(pai) = caminho.parent() {
            std::fs::create_dir_all(pai)?;
        }
        std::fs::write(caminho, serde_json::to_string_pretty(self).unwrap_or_default())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Resultado {
    Ok,
    TentarDepois,
    Descartar,
}

pub const FILA_MAX: usize = 50;
/// Fotos guardadas na fila; as mais velhas seguem só com o texto, para a fila não crescer
/// demais quando o servidor fica muito tempo fora. Cabe o /print de 50 janelas de uma vez
/// (um JPEG de 1600x900 tem uns 300 KB; 50 dão uns 20 MB de memória no pior caso).
pub const FOTOS_MAX: usize = 50;

#[derive(Debug, Default)]
pub struct Fila {
    itens: VecDeque<Value>,
}

impl Fila {
    pub fn por(&mut self, v: Value) {
        if self.itens.len() >= FILA_MAX {
            self.itens.pop_front();
        }
        self.itens.push_back(v);
        if self.itens.iter().filter(|v| v.get("foto").is_some()).count() > FOTOS_MAX {
            if let Some(o) = self.itens.iter_mut().filter_map(|v| v.as_object_mut()).find(|o| o.contains_key("foto")) {
                o.remove("foto");
            }
        }
    }
    pub fn len(&self) -> usize {
        self.itens.len()
    }
    /// Manda na ordem. Para no primeiro que precisa tentar de novo, para não embaralhar.
    pub fn esvaziar(&mut self, mut enviar: impl FnMut(&Value) -> Resultado) {
        while let Some(v) = self.itens.front() {
            match enviar(v) {
                Resultado::TentarDepois => return,
                Resultado::Ok | Resultado::Descartar => {
                    self.itens.pop_front();
                }
            }
        }
    }
}

/// Resposta do `GET /pcs/eu`.
#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct Eu {
    pub nome: String,
    pub telegram_ligado: bool,
    /// Alguém mandou /print no Telegram: mandar o print das janelas.
    #[serde(default)]
    pub print_pedido: bool,
}

#[derive(Clone)]
pub struct Nuvem {
    agente: ureq::Agent,
    base: String,
    caminho: std::path::PathBuf,
    cred: Option<Credenciais>,
}

fn classificar(r: Result<ureq::Response, ureq::Error>) -> Resultado {
    match r {
        Ok(_) => Resultado::Ok,
        Err(ureq::Error::Status(c, _)) if c >= 500 || c == 429 => Resultado::TentarDepois,
        Err(ureq::Error::Status(_, _)) => Resultado::Descartar,
        Err(ureq::Error::Transport(_)) => Resultado::TentarDepois,
    }
}

impl Nuvem {
    pub fn nova(caminho_credenciais: std::path::PathBuf) -> Nuvem {
        Nuvem {
            agente: ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(10)).build(),
            base: SERVIDOR.trim_end_matches('/').to_string(),
            cred: Credenciais::ler(&caminho_credenciais),
            caminho: caminho_credenciais,
        }
    }

    /// O endereço do servidor foi posto na hora de compilar?
    pub fn configurada(&self) -> bool {
        self.base.starts_with("https://")
    }

    pub fn tem_cadastro(&self) -> bool {
        self.cred.is_some()
    }

    fn auth(&self) -> Option<String> {
        self.cred.as_ref().map(|c| format!("Bearer {}.{}", c.id, c.chave))
    }

    fn pedir(&self, metodo: &str, rota: &str) -> Option<ureq::Request> {
        Some(self.agente.request(metodo, &format!("{}{}", self.base, rota)).set("Authorization", &self.auth()?))
    }

    /// Garante que este PC tem cadastro no servidor. Se o servidor não conhece mais a chave,
    /// cadastra de novo.
    pub fn garantir_pc(&mut self, nome: &str) -> Result<(), String> {
        if !self.configurada() {
            return Err("O endereço do servidor ainda não foi configurado nesta versão.".into());
        }
        if self.cred.is_some() {
            match self.eu() {
                Ok(_) => return Ok(()),
                Err(e) if e != "nao_autorizado" => return Err(e),
                Err(_) => self.cred = None,
            }
        }
        let nome: String = nome.trim().chars().take(40).collect();
        let nome = if nome.is_empty() { "Meu PC".to_string() } else { nome };
        let r = self
            .agente
            .post(&format!("{}/pcs", self.base))
            .send_json(serde_json::json!({ "nome": nome }))
            .map_err(|e| erro_legivel(&e))?;
        let c: Credenciais = r.into_json().map_err(|_| "Resposta estranha do servidor.".to_string())?;
        c.gravar(&self.caminho).map_err(|e| format!("Não consegui salvar o cadastro: {e}"))?;
        self.cred = Some(c);
        Ok(())
    }

    pub fn eu(&self) -> Result<Eu, String> {
        let r = self.pedir("GET", "/pcs/eu").ok_or("sem cadastro")?.call();
        match r {
            Ok(r) => r.into_json().map_err(|_| "Resposta estranha do servidor.".into()),
            Err(ureq::Error::Status(401, _)) => Err("nao_autorizado".into()),
            Err(e) => Err(erro_legivel(&e)),
        }
    }

    /// Bosses e mobs de evento do servidor do jogo, guardados na nuvem (tabela mobs_evento).
    pub fn mobs_evento(&self) -> Result<Vec<String>, String> {
        let r = self.pedir("GET", "/mobs-evento").ok_or("sem cadastro")?.call().map_err(|e| erro_legivel(&e))?;
        let v: Value = r.into_json().map_err(|_| "Resposta estranha do servidor.".to_string())?;
        let nomes = v["nomes"].as_array().ok_or("Resposta estranha do servidor.")?;
        Ok(nomes.iter().filter_map(|n| n.as_str().map(String::from)).collect())
    }

    /// Link do bot com um código novo, para ligar o Telegram.
    pub fn codigo(&self) -> Result<String, String> {
        let r = self.pedir("POST", "/pcs/codigo").ok_or("sem cadastro")?.call().map_err(|e| erro_legivel(&e))?;
        let v: Value = r.into_json().map_err(|_| "Resposta estranha do servidor.".to_string())?;
        v["link"].as_str().map(String::from).ok_or_else(|| "Resposta estranha do servidor.".into())
    }

    /// Sinal de vida. Leva o nome do PC, para o servidor seguir o nome escolhido na aba.
    pub fn sinal(&self, janelas: usize, ligada: bool, nome: &str) -> Resultado {
        let nome: String = nome.trim().chars().take(40).collect();
        match self.pedir("POST", "/sinal") {
            Some(p) => classificar(p.send_json(serde_json::json!({ "janelas": janelas, "vigia_ligada": ligada, "nome": nome }))),
            None => Resultado::TentarDepois,
        }
    }

    pub fn evento(&self, v: &Value) -> Resultado {
        match self.pedir("POST", "/eventos") {
            // Com foto o envio é maior: mais tempo antes de desistir.
            Some(p) if v.get("foto").is_some() => classificar(p.timeout(std::time::Duration::from_secs(40)).send_json(v.clone())),
            Some(p) => classificar(p.send_json(v.clone())),
            None => Resultado::TentarDepois,
        }
    }
}

fn erro_legivel(e: &ureq::Error) -> String {
    match e {
        ureq::Error::Status(409, _) => "O Telegram ainda não foi ligado.".into(),
        ureq::Error::Status(c, _) => format!("O servidor recusou o pedido (código {c})."),
        ureq::Error::Transport(_) => "Sem conexão com o servidor de alertas.".into(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn fila_guarda_no_maximo_50() {
        let mut f = Fila::default();
        for i in 0..60 {
            f.por(json!({ "n": i }));
        }
        assert_eq!(f.len(), 50);
        let mut vistos = vec![];
        f.esvaziar(|v| {
            vistos.push(v["n"].as_i64().unwrap());
            Resultado::Ok
        });
        assert_eq!(vistos.first(), Some(&10));
        assert_eq!(vistos.last(), Some(&59));
        assert_eq!(f.len(), 0);
    }

    #[test]
    fn fila_guarda_so_as_fotos_mais_novas() {
        let mut f = Fila::default();
        for i in 0..FOTOS_MAX as i64 + 2 {
            f.por(json!({ "n": i, "foto": "x" }));
        }
        let mut com_foto = vec![];
        f.esvaziar(|v| {
            if v.get("foto").is_some() {
                com_foto.push(v["n"].as_i64().unwrap());
            }
            Resultado::Ok
        });
        assert_eq!(com_foto, (2..FOTOS_MAX as i64 + 2).collect::<Vec<_>>(), "um /print de 7 janelas não perde foto");
    }

    #[test]
    fn fila_para_no_primeiro_tentar_depois() {
        let mut f = Fila::default();
        for i in 0..3 {
            f.por(json!({ "n": i }));
        }
        let mut chamadas = 0;
        f.esvaziar(|v| {
            chamadas += 1;
            if v["n"] == 1 { Resultado::TentarDepois } else { Resultado::Ok }
        });
        assert_eq!(chamadas, 2);
        assert_eq!(f.len(), 2);
    }

    #[test]
    fn fila_descarta_o_que_nao_serve() {
        let mut f = Fila::default();
        f.por(json!({ "n": 0 }));
        f.por(json!({ "n": 1 }));
        f.esvaziar(|v| if v["n"] == 0 { Resultado::Descartar } else { Resultado::Ok });
        assert_eq!(f.len(), 0);
    }

    #[test]
    fn credenciais_gravam_e_leem() {
        let dir = std::env::temp_dir().join(format!("mu-macro-teste-{}", std::process::id()));
        let caminho = dir.join("sub").join("credenciais.json");
        assert_eq!(Credenciais::ler(&caminho), None);
        let c = Credenciais { id: "abc".into(), chave: "123".into() };
        c.gravar(&caminho).unwrap();
        assert_eq!(Credenciais::ler(&caminho), Some(c));
        std::fs::write(&caminho, "lixo").unwrap();
        assert_eq!(Credenciais::ler(&caminho), None);
        let _ = std::fs::remove_dir_all(dir);
    }
}
