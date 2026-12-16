//! Configuração: perfis, combo, poções, atalhos, calibração e o arquivo config.json.
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Recurso {
    Hp,
    Sd,
    Mana,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Botao {
    Esquerdo,
    Direito,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo")]
pub enum Passo {
    Tecla { tecla: String, espera_ms: u32 },
    Clique { botao: Botao, espera_ms: u32 },
    Esperar { ms: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ModoCombo {
    #[default]
    Segurar,
    Alternar,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Combo {
    pub passos: Vec<Passo>,
    pub modo: ModoCombo,
    pub gatilho: String,
}

impl Default for Combo {
    fn default() -> Self {
        Combo { passos: vec![], modo: ModoCombo::Segurar, gatilho: "X2".into() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegraPocao {
    pub recurso: Recurso,
    pub ligado: bool,
    pub limite_pct: u8,
    pub tecla: String,
    pub espera_min_ms: u32,
}

impl RegraPocao {
    pub fn padrao(recurso: Recurso) -> Self {
        RegraPocao { recurso, ligado: false, limite_pct: 50, tecla: String::new(), espera_min_ms: 1000 }
    }
}

/// A ordem de `regras` é a prioridade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pocoes {
    pub regras: Vec<RegraPocao>,
    pub gatilho: String,
    pub queda_brusca_pct: u8,
}

impl Default for Pocoes {
    fn default() -> Self {
        Pocoes {
            regras: vec![
                RegraPocao::padrao(Recurso::Hp),
                RegraPocao::padrao(Recurso::Sd),
                RegraPocao::padrao(Recurso::Mana),
            ],
            gatilho: "X1".into(),
            queda_brusca_pct: 25,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Atalhos {
    pub parar_tudo: String,
    pub proximo_perfil: String,
}

impl Default for Atalhos {
    fn default() -> Self {
        Atalhos { parar_tudo: "F12".into(), proximo_perfil: String::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Perfil {
    pub nome: String,
    pub combo: Combo,
    pub pocoes: Pocoes,
    pub atalhos: Atalhos,
}

impl Default for Perfil {
    fn default() -> Self {
        Perfil {
            nome: "Padrão".into(),
            combo: Combo::default(),
            pocoes: Pocoes::default(),
            atalhos: Atalhos::default(),
        }
    }
}

/// Coordenadas de 0 a 1 dentro da área cliente da janela do MU.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Barra {
    pub recurso: Recurso,
    pub topo: (f32, f32),
    pub fundo: (f32, f32),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Calibracao {
    pub largura: u32,
    pub altura: u32,
    pub barras: Vec<Barra>,
}

/// Onde fica o número do HP e como são os dígitos do jogo, aprendidos na calibração.
/// Vale para janelas do tamanho `largura` x `altura`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NumeroHp {
    pub largura: u32,
    pub altura: u32,
    /// (x0, y0, x1, y1) de 0 a 1 na área cliente. `None` até o HP ser marcado.
    pub regiao: Option<(f32, f32, f32, f32)>,
    pub digitos: Vec<crate::numeros::Glifo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FiltroJanela {
    pub exe_contem: String,
    pub titulo_contem: String,
}

impl Default for FiltroJanela {
    fn default() -> Self {
        FiltroJanela { exe_contem: "main.exe".into(), titulo_contem: "MU".into() }
    }
}

/// Alertas de desconexão (vigia de todas as janelas do MU).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alertas {
    pub ligado: bool,
    /// Minutos com a imagem parada antes de avisar (1 a 30).
    pub minutos_parada: u32,
    /// Nome deste PC nas mensagens. Vazio usa o nome do Windows.
    pub nome_pc: String,
}

impl Default for Alertas {
    fn default() -> Self {
        Alertas { ligado: false, minutos_parada: 3, nome_pc: String::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub versao: u32,
    pub perfis: Vec<Perfil>,
    pub perfil_ativo: usize,
    pub janela: FiltroJanela,
    pub max_teclas_por_seg: u32,
    pub segurar_tecla_ms: u32,
    pub calibracoes: Vec<Calibracao>,
    pub alertas: Alertas,
    pub numero_hp: Option<NumeroHp>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            versao: 1,
            perfis: vec![Perfil::default()],
            perfil_ativo: 0,
            janela: FiltroJanela::default(),
            max_teclas_por_seg: 20,
            segurar_tecla_ms: 30,
            calibracoes: vec![],
            alertas: Alertas::default(),
            numero_hp: None,
        }
    }
}

impl Config {
    /// Perfil ativo. Se o índice estiver fora, usa o primeiro.
    pub fn perfil(&self) -> &Perfil {
        self.perfis.get(self.perfil_ativo).unwrap_or(&self.perfis[0])
    }

    pub fn calibracao_para(&self, w: u32, h: u32) -> Option<&Calibracao> {
        self.calibracoes.iter().find(|c| c.largura == w && c.altura == h)
    }
}

/// Confere se a config pode ser salva. A mensagem de erro aparece para o usuário.
pub fn validar(cfg: &Config) -> Result<(), String> {
    if cfg.perfis.is_empty() {
        return Err("Precisa ter pelo menos um perfil.".into());
    }
    if cfg.perfil_ativo >= cfg.perfis.len() {
        return Err("O perfil ativo não existe.".into());
    }
    if cfg.max_teclas_por_seg == 0 {
        return Err("Teclas por segundo precisa ser maior que zero.".into());
    }
    if !(1..=30).contains(&cfg.alertas.minutos_parada) {
        return Err("Tela parada: use de 1 a 30 minutos.".into());
    }
    for p in &cfg.perfis {
        let mut teclas: Vec<(&str, &str)> = p
            .pocoes
            .regras
            .iter()
            .map(|r| (r.tecla.as_str(), "poção"))
            .collect();
        for passo in &p.combo.passos {
            if let Passo::Tecla { tecla, .. } = passo {
                teclas.push((tecla.as_str(), "combo"));
            }
        }
        for (t, onde) in teclas {
            if !t.trim().is_empty() && crate::teclas::vk(t).is_none() {
                return Err(format!(
                    "Perfil \"{}\": a tecla \"{}\" ({}) não existe. Ex.: 1, Q, F5, Num3.",
                    p.nome,
                    t.trim(),
                    onde
                ));
            }
        }
        let campos = [
            ("combo", &p.combo.gatilho),
            ("poções", &p.pocoes.gatilho),
            ("parar tudo", &p.atalhos.parar_tudo),
            ("próximo perfil", &p.atalhos.proximo_perfil),
        ];
        let mut vistos: Vec<(&str, String)> = vec![];
        for (nome, valor) in campos {
            let v = valor.trim();
            if v.is_empty() {
                continue;
            }
            let chave = normalizar_gatilho(v)
                .map_err(|e| format!("Perfil \"{}\", atalho de {}: {}", p.nome, nome, e))?;
            if let Some((outro, _)) = vistos.iter().find(|(_, k)| *k == chave) {
                return Err(format!(
                    "Perfil \"{}\": o atalho \"{}\" está repetido em {} e {}.",
                    p.nome, v, outro, nome
                ));
            }
            vistos.push((nome, chave));
        }
    }
    Ok(())
}

fn normalizar_gatilho(s: &str) -> Result<String, String> {
    let mut g = crate::teclas::parse_gatilho(s)?;
    // Botão do mouse dispara com qualquer modificador, então "Ctrl+X1" é o mesmo que "X1".
    if matches!(g.codigo, crate::teclas::Codigo::MouseX1 | crate::teclas::Codigo::MouseX2) {
        g.mods = Default::default();
    }
    Ok(format!("{:?}", g))
}

/// Lê a config. Se não existe, devolve o padrão. Se está quebrada, guarda uma cópia
/// em `<nome>.quebrado` e devolve o padrão.
pub fn carregar(caminho: &Path) -> Config {
    let bytes = match ler_com_paciencia(caminho) {
        Ok(b) => b,
        Err(_) => return Config::default(),
    };
    let sem_bom = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    let lido = std::str::from_utf8(sem_bom)
        .ok()
        .and_then(|t| serde_json::from_str::<Config>(t).ok());
    match lido {
        Some(mut c) => {
            if c.perfis.is_empty() {
                c.perfis.push(Perfil::default());
            }
            if c.perfil_ativo >= c.perfis.len() {
                c.perfil_ativo = 0;
            }
            c
        }
        None => {
            let mut bak = caminho.as_os_str().to_owned();
            bak.push(".quebrado");
            let _ = fs::write(Path::new(&bak), &bytes);
            Config::default()
        }
    }
}

/// Lê o arquivo. Se ele existe mas está travado (antivírus, editor), tenta mais algumas vezes.
fn ler_com_paciencia(caminho: &Path) -> std::io::Result<Vec<u8>> {
    let mut ultimo = None;
    for _ in 0..5 {
        match fs::read(caminho) {
            Ok(b) => return Ok(b),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(e),
            Err(e) => ultimo = Some(e),
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    Err(ultimo.unwrap())
}

/// Salva com escrita segura (arquivo temporário e troca de nome).
pub fn salvar(caminho: &Path, cfg: &Config) -> Result<(), String> {
    if let Some(pasta) = caminho.parent() {
        fs::create_dir_all(pasta).map_err(|e| format!("Não consegui criar a pasta: {e}"))?;
    }
    let texto = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    let mut tmp = caminho.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = Path::new(&tmp);
    fs::write(tmp, texto).map_err(|e| format!("Não consegui salvar: {e}"))?;
    fs::rename(tmp, caminho).map_err(|e| format!("Não consegui salvar: {e}"))
}
