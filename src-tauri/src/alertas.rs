//! Thread da vigia: olha todas as janelas do MU, avisa o servidor e manda sinal de vida.
//! Só lê as janelas; quem aperta tecla é o motor, e só no MU da frente.
use crate::nuvem::{Fila, Nuvem, Resultado};
use crate::prints;
use crate::servico::caminho_config;
use crate::win::captura::{jpg, Quadro};
use crate::win::{janelas_mu, ocr};
use crate::win::janelas_mu::Motivos;
use base64::Engine;
use mu_macro_core::matador::{classificar, mapa_do_titulo, personagem_do_titulo, semelhanca, Banco, Causa, Kill};
use mu_macro_core::perfil::Config;
use mu_macro_core::vigia::{EstadoJanela, EventoVigia, Vigia};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

/// 2 s: a morte dura pouco na tela antes de o personagem voltar na cidade.
const PASSO: Duration = Duration::from_secs(2);
const SINAL_MS: u64 = 2 * 60_000;
/// Enquanto o Telegram não está ligado, pergunta ao servidor com mais frequência.
const CONFERIR_LIGACAO_MS: u64 = 15_000;
const CADASTRO_DE_NOVO_MS: u64 = 60_000;
/// De quanto em quanto tempo baixa de novo a lista de bosses e mobs de evento.
const MOBS_EVENTO_MS: u64 = 6 * 3_600_000;
/// Espera antes de reenviar a fila depois de uma falha de conexão.
const FILA_DE_NOVO_MS: u64 = 30_000;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct EstadoAlertas {
    pub ligado: bool,
    /// `None` enquanto ainda não deu para perguntar ao servidor.
    pub telegram_ligado: Option<bool>,
    pub janelas: Vec<EstadoJanela>,
    pub pendentes: usize,
    pub erro: Option<String>,
}

#[derive(Clone)]
pub struct Alertas {
    pub estado: Arc<Mutex<EstadoAlertas>>,
    pub nuvem: Arc<Mutex<Nuvem>>,
}

pub fn caminho_credenciais() -> std::path::PathBuf {
    caminho_config().with_file_name("credenciais.json")
}

/// Nome do PC que aparece no Telegram: o da configuração ou o do Windows.
pub fn nome_do_pc(cfg: &Config) -> String {
    let n = cfg.alertas.nome_pc.trim();
    if !n.is_empty() {
        return n.to_string();
    }
    std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Meu PC".into())
}

impl Alertas {
    pub fn novo() -> Alertas {
        Alertas {
            estado: Arc::new(Mutex::new(EstadoAlertas::default())),
            nuvem: Arc::new(Mutex::new(Nuvem::nova(caminho_credenciais()))),
        }
    }
}

/// O evento no formato que o servidor espera em `POST /eventos`, com a foto (JPEG) se houver.
pub fn evento_para_json(ev: &EventoVigia, foto: Option<&[u8]>) -> Value {
    let mut v = match ev {
        EventoVigia::JanelaFechada { nome } => json!({ "tipo": "janela_fechada", "janela": nome }),
        EventoVigia::TelaParada { nome, minutos } => json!({ "tipo": "tela_parada", "janela": nome, "minutos": minutos }),
        EventoVigia::Morreu { nome } => json!({ "tipo": "morreu", "janela": nome }),
    };
    if let Some(f) = foto.filter(|f| !f.is_empty()) {
        v["foto"] = json!(base64::engine::general_purpose::STANDARD.encode(f));
    }
    v
}

/// Na morte: o personagem (do título da janela), o que o matou e o mapa, se o título mostrar.
#[derive(Debug, Clone, PartialEq)]
pub struct InfoMorte {
    pub personagem: String,
    pub causa: Causa,
    pub mapa: Option<String>,
}

impl InfoMorte {
    /// (causa, matador) para o servidor e o relatório.
    fn causa_e_matador(&self) -> (&'static str, &str) {
        match &self.causa {
            Causa::Player(m) => ("player", m),
            Causa::Mob(m) => ("mob", m),
            Causa::Spot => ("spot", "mobs do spot"),
        }
    }

    fn por_no_json(&self, v: &mut Value) {
        let (causa, matador) = self.causa_e_matador();
        v["personagem"] = json!(self.personagem);
        v["causa"] = json!(causa);
        v["matador"] = json!(matador);
        if let Some(m) = &self.mapa {
            v["mapa"] = json!(m);
        }
    }
}

/// Quanto tempo uma frase "X KILLED Y" lida continua valendo para explicar uma morte.
const FRASE_MS: u64 = 15_000;

/// As frases lidas nos últimos segundos em cada janela e o banco de nomes aprendido com elas.
struct Frases {
    banco: Banco,
    recentes: Vec<(u64, isize, Kill)>,
    mudou: bool,
}

impl Frases {
    fn arquivo() -> std::path::PathBuf {
        prints::pasta().join("banco_nomes.json")
    }

    fn carregar() -> Frases {
        let banco = std::fs::read_to_string(Self::arquivo()).ok().and_then(|t| serde_json::from_str(&t).ok());
        Frases { banco: banco.unwrap_or_else(Banco::novo), recentes: vec![], mudou: false }
    }

    /// A mesma frase fica alguns segundos na tela e aparece em todas as janelas: só aprende uma vez.
    fn ler(&mut self, agora: u64, hwnd: isize, kills: Vec<Kill>, meus: &[String]) {
        self.recentes.retain(|(t, ..)| agora.saturating_sub(*t) < FRASE_MS);
        for k in kills {
            let ja_vista = self.recentes.iter().any(|(_, _, r)| semelhanca(&r.matador, &k.matador) >= 0.85 && semelhanca(&r.vitima, &k.vitima) >= 0.85);
            if !ja_vista {
                self.banco.aprender(&k, meus);
                self.mudou = true;
            }
            self.recentes.push((agora, hwnd, k));
        }
    }

    fn causa(&self, hwnd: isize, personagem: &str) -> Causa {
        let kills: Vec<Kill> = self.recentes.iter().filter(|(_, h, _)| *h == hwnd).map(|(_, _, k)| k.clone()).collect();
        classificar(&kills, personagem, &self.banco)
    }

    fn salvar(&mut self) {
        if !self.mudou {
            return;
        }
        self.mudou = false;
        let _ = std::fs::create_dir_all(prints::pasta());
        if let Ok(t) = serde_json::to_string_pretty(&self.banco) {
            if let Err(e) = std::fs::write(Self::arquivo(), t) {
                eprintln!("não consegui salvar o banco de nomes: {e}");
            }
        }
    }
}

fn nome_e_pasta(ev: &EventoVigia) -> (&str, &'static str) {
    match ev {
        EventoVigia::JanelaFechada { nome } => (nome, "janela_fechada"),
        EventoVigia::TelaParada { nome, .. } => (nome, "tela_parada"),
        EventoVigia::Morreu { nome } => (nome, "mortes"),
    }
}

/// Como o MU Alerta antigo: som na morte, print guardado no PC, morte no relatório e foto no Telegram.
fn registrar(ev: &EventoVigia, q: Option<&Quadro>, info: Option<&InfoMorte>) -> Value {
    if matches!(ev, EventoVigia::Morreu { .. }) {
        prints::som_morte();
    }
    let mut v = match q {
        None => evento_para_json(ev, None),
        Some(q) => {
            let (nome, pasta) = nome_e_pasta(ev);
            let (base, hora) = (prints::pasta(), prints::agora());
            match prints::salvar(&base, pasta, nome, &hora, q) {
                Ok(arq) if pasta == "mortes" => {
                    let (causa, matador) = info.map(|i| i.causa_e_matador()).unwrap_or(("", ""));
                    let (pers, mapa) = info.map(|i| (i.personagem.as_str(), i.mapa.as_deref().unwrap_or(""))).unwrap_or(("", ""));
                    let _ = prints::anotar_morte(&base, &hora, nome, &arq, &[pers, causa, matador, mapa]);
                }
                Ok(_) => {}
                Err(e) => eprintln!("não consegui salvar o print: {e}"),
            }
            evento_para_json(ev, Some(&jpg(q)))
        }
    };
    if let Some(i) = info {
        i.por_no_json(&mut v);
    }
    v
}

/// Resposta ao /print do Telegram: a foto de cada janela (ou o aviso de que não há janela).
/// Janela sem imagem agora leva o motivo; se tiver uma imagem de antes, vai com a hora dela.
fn pedido_de_print(janelas: &[EstadoJanela], ultimos: &HashMap<isize, Quadro>, horas: &HashMap<isize, String>, motivos: &Motivos) -> Vec<Value> {
    if janelas.is_empty() {
        return vec![json!({ "tipo": "print" })];
    }
    janelas
        .iter()
        .map(|j| {
            let mut v = json!({ "tipo": "print", "janela": j.nome });
            if let Some(q) = ultimos.get(&j.hwnd) {
                v["foto"] = json!(base64::engine::general_purpose::STANDARD.encode(jpg(q)));
            }
            if let Some(m) = motivos.get(&j.hwnd) {
                v["motivo"] = json!(m);
                if let Some(h) = horas.get(&j.hwnd).filter(|_| v.get("foto").is_some()) {
                    v["antiga"] = json!(h);
                }
            }
            v
        })
        .collect()
}

/// Hora de mandar sinal? Sempre que a vigia muda (ligou ou desligou, ou ainda não foi
/// contado ao servidor desde que o programa abriu) e, fora isso, a cada `SINAL_MS`.
pub fn precisa_sinal(agora: u64, ultimo_sinal: Option<u64>, contado: Option<bool>, ligado: bool) -> bool {
    contado != Some(ligado) || ultimo_sinal.map_or(true, |t| agora.saturating_sub(t) >= SINAL_MS)
}

/// Dorme até o próximo passo, mas acorda na hora se a vigia for ligada ou desligada.
fn dormir(cfg: &Arc<Mutex<Config>>, ligado: bool) {
    let fim = Instant::now() + PASSO;
    while Instant::now() < fim {
        std::thread::sleep(Duration::from_millis(200));
        if cfg.lock().map(|c| c.alertas.ligado != ligado).unwrap_or(false) {
            return;
        }
    }
}

pub fn iniciar(app: AppHandle, cfg: Arc<Mutex<Config>>, a: Alertas) {
    std::thread::spawn(move || {
        let inicio = Instant::now();
        let mut vigia = Vigia::new();
        let mut fila = Fila::default();
        // Com cadastro de antes, o servidor já conhece este PC: conta a ele como a vigia está,
        // mesmo que ela abra desligada.
        let mut cadastrado = a.nuvem.lock().map(|n| n.tem_cadastro()).unwrap_or(false);
        let mut ultimo_cadastro: Option<u64> = None;
        let mut ultimo_sinal: Option<u64> = None;
        let mut ultima_conferida: Option<u64> = None;
        let mut contado: Option<bool> = None;
        let mut emitido = EstadoAlertas::default();
        // Última imagem de cada janela vigiada: a janela que fechou ainda tem o seu print.
        let mut ultimos: HashMap<isize, Quadro> = HashMap::new();
        let mut horas: HashMap<isize, String> = HashMap::new();
        let mut motivos = Motivos::new();
        let mut frases = Frases::carregar();
        let mut ultima_lista: Option<u64> = None;
        let mut fila_espera: Option<u64> = None;
        loop {
            let agora = inicio.elapsed().as_millis() as u64;
            let (al, filtro, nome, num_hp, cal) = {
                let c = cfg.lock().unwrap();
                (c.alertas.clone(), c.janela.clone(), nome_do_pc(&c), c.numero_hp.clone(), c.calibracoes.clone())
            };
            let mut st = a.estado.lock().map(|s| s.clone()).unwrap_or_default();
            st.ligado = al.ligado;

            // A rede usa uma cópia da nuvem, para os botões da aba não esperarem a vigia.
            let mut nuvem = a.nuvem.lock().unwrap().clone();

            // Cadastro no servidor: só depois que a vigia for ligada uma vez.
            if al.ligado && !cadastrado && ultimo_cadastro.map_or(true, |t| agora - t >= CADASTRO_DE_NOVO_MS) {
                ultimo_cadastro = Some(agora);
                match nuvem.garantir_pc(&nome) {
                    Ok(()) => {
                        cadastrado = true;
                        st.erro = None;
                        if let Ok(mut n) = a.nuvem.lock() {
                            *n = nuvem.clone();
                        }
                    }
                    Err(e) => st.erro = Some(e),
                }
            }

            if al.ligado {
                let (vistos, quadros, agora_sem) = janelas_mu::listar(&filtro, num_hp.as_ref(), &cal);
                motivos = agora_sem;
                let antes = vigia.estado();
                let eventos = vigia.passo(agora, &vistos, janelas_mu::existe, al.minutos_parada);
                st.janelas = vigia.estado();
                let meus: Vec<String> = vistos.iter().filter_map(|v| personagem_do_titulo(&v.titulo)).collect();
                for (h, q) in &quadros {
                    frases.ler(agora, *h, ocr::ler_kills(q), &meus);
                }
                frases.salvar();
                let hora = prints::agora().hora[..5].to_string();
                horas.extend(quadros.keys().map(|h| (*h, hora.clone())));
                ultimos.extend(quadros);
                for ev in eventos {
                    let nome = nome_e_pasta(&ev).0;
                    let hwnd = antes.iter().chain(&st.janelas).find(|j| j.nome == nome).map(|j| j.hwnd);
                    let info = match (&ev, hwnd) {
                        (EventoVigia::Morreu { .. }, Some(h)) => {
                            let titulo = vistos.iter().find(|v| v.hwnd == h).map_or("", |v| v.titulo.as_str());
                            let personagem = personagem_do_titulo(titulo).unwrap_or_else(|| nome.to_string());
                            Some(InfoMorte { causa: frases.causa(h, &personagem), personagem, mapa: mapa_do_titulo(titulo) })
                        }
                        _ => None,
                    };
                    // Morte para boss ou mob de evento: só fica no relatório, sem print nem Telegram.
                    if let Some(i @ InfoMorte { causa: Causa::Mob(m), .. }) = &info {
                        let (base, hora) = (prints::pasta(), prints::agora());
                        let _ = prints::anotar_morte(&base, &hora, nome, std::path::Path::new(""), &[&i.personagem, "mob", m, i.mapa.as_deref().unwrap_or("")]);
                        continue;
                    }
                    fila.por(registrar(&ev, hwnd.and_then(|h| ultimos.get(&h)), info.as_ref()));
                }
                ultimos.retain(|h, _| st.janelas.iter().any(|j| j.hwnd == *h));
                horas.retain(|h, _| ultimos.contains_key(h));
            } else {
                vigia = Vigia::new();
                st.janelas = vec![];
                ultimos.clear();
                horas.clear();
                motivos.clear();
            }

            if cadastrado {
                if precisa_sinal(agora, ultimo_sinal, contado, al.ligado) {
                    match nuvem.sinal(st.janelas.len(), al.ligado, &nome) {
                        Resultado::Ok => {
                            contado = Some(al.ligado);
                            st.erro = None;
                        }
                        // Recusado (cadastro apagado no servidor): não adianta insistir a cada passo.
                        Resultado::Descartar => contado = Some(al.ligado),
                        Resultado::TentarDepois => st.erro = Some("Sem conexão com o servidor de alertas.".into()),
                    }
                    ultimo_sinal = Some(agora);
                }
                let esperando = st.telegram_ligado != Some(true);
                let intervalo = if esperando { CONFERIR_LIGACAO_MS } else { SINAL_MS };
                if al.ligado && ultima_conferida.map_or(true, |t| agora - t >= intervalo) {
                    ultima_conferida = Some(agora);
                    match nuvem.eu() {
                        Ok(eu) => {
                            st.telegram_ligado = Some(eu.telegram_ligado);
                            if eu.print_pedido {
                                for v in pedido_de_print(&st.janelas, &ultimos, &horas, &motivos) {
                                    fila.por(v);
                                }
                            }
                        }
                        Err(e) if e == "nao_autorizado" => cadastrado = false,
                        Err(_) => {}
                    }
                }
                if ultima_lista.map_or(true, |t| agora - t >= MOBS_EVENTO_MS) {
                    // Hora guardada antes: sem internet não tenta de novo a cada passo (10 s cada).
                    ultima_lista = Some(agora);
                    if let Ok(nomes) = nuvem.mobs_evento() {
                        if !nomes.is_empty() && nomes != frases.banco.eventos {
                            frases.banco.eventos = nomes;
                            frases.mudou = true;
                            frases.salvar();
                        }
                    }
                }
                // Depois de uma falha, espera antes de tentar de novo: cada envio pode levar até 40 s.
                if fila_espera.map_or(true, |t| agora >= t) {
                    let mut falhou = false;
                    fila.esvaziar(|v| {
                        let r = nuvem.evento(v);
                        falhou |= r == Resultado::TentarDepois;
                        r
                    });
                    fila_espera = falhou.then_some(agora + FILA_DE_NOVO_MS);
                }
            }
            st.pendentes = fila.len();

            if let Ok(mut s) = a.estado.lock() {
                *s = st.clone();
            }
            if st != emitido {
                let _ = app.emit("alertas", &st);
                emitido = st;
            }
            dormir(&cfg, al.ligado);
        }
    });
}

#[cfg(test)]
mod testes {
    use super::*;
    use mu_macro_core::matador::achar_kills;

    #[test]
    fn desligar_a_vigia_avisa_o_servidor_na_hora() {
        // Abriu com a vigia desligada e já tem cadastro: conta ao servidor logo de cara.
        assert!(precisa_sinal(0, None, None, false));
        // Ligada e contada há pouco: espera os 2 minutos.
        assert!(!precisa_sinal(10_000, Some(0), Some(true), true));
        // Desligou agora: manda na hora, sem esperar os 2 minutos.
        assert!(precisa_sinal(10_000, Some(0), Some(true), false));
        // Desligada e já contada: só o sinal normal de 2 em 2 minutos.
        assert!(!precisa_sinal(60_000, Some(0), Some(false), false));
        assert!(precisa_sinal(SINAL_MS, Some(0), Some(false), false));
    }

    #[test]
    fn evento_vira_json_do_servidor() {
        assert_eq!(
            evento_para_json(&EventoVigia::JanelaFechada { nome: "MU 1".into() }, None),
            json!({ "tipo": "janela_fechada", "janela": "MU 1" })
        );
        assert_eq!(
            evento_para_json(&EventoVigia::TelaParada { nome: "MU 2".into(), minutos: 3 }, Some(&[])),
            json!({ "tipo": "tela_parada", "janela": "MU 2", "minutos": 3 })
        );
        assert_eq!(
            evento_para_json(&EventoVigia::Morreu { nome: "MU 3".into() }, Some(&[1, 2, 3])),
            json!({ "tipo": "morreu", "janela": "MU 3", "foto": "AQID" })
        );
    }

    #[test]
    fn morte_leva_quem_matou_para_o_servidor() {
        let mut f = Frases { banco: Banco::novo(), recentes: vec![], mudou: false };
        let meus = vec!["KamiK".to_string()];
        let linhas = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        f.ler(0, 1, achar_kills(&linhas(&["xyter KILLED Hydra"])), &meus);
        f.ler(2_000, 2, achar_kills(&linhas(&["xyter KILLED Hydra"])), &meus); // mesma frase na outra janela
        assert_eq!(f.banco.mobs.get("Hydra"), Some(&2), "Hydra começa com 1 e conta uma vez só");
        assert_eq!(f.causa(1, "KamiK"), Causa::Spot);
        f.ler(4_000, 1, achar_kills(&linhas(&["XiTeR. KILLED BKamiK.."])), &meus);
        assert_eq!(f.causa(1, "KamiK"), Causa::Player("XiTeR".into()));
        assert_eq!(f.causa(2, "KamiK"), Causa::Spot, "a frase de outra janela não conta");
        f.ler(4_000 + FRASE_MS, 1, vec![], &meus);
        assert_eq!(f.causa(1, "KamiK"), Causa::Spot, "frase velha já não explica a morte");

        let info = InfoMorte { personagem: "KamiK".into(), causa: Causa::Player("XiTeR".into()), mapa: Some("Kanturu".into()) };
        let mut v = evento_para_json(&EventoVigia::Morreu { nome: "MU 1".into() }, None);
        info.por_no_json(&mut v);
        assert_eq!(v, json!({ "tipo": "morreu", "janela": "MU 1", "personagem": "KamiK", "causa": "player", "matador": "XiTeR", "mapa": "Kanturu" }));
    }

    #[test]
    fn print_pedido_manda_cada_janela() {
        use mu_macro_core::vigia::SituacaoJanela;
        let j = |hwnd: isize, nome: &str| EstadoJanela { hwnd, nome: nome.into(), situacao: SituacaoJanela::Ok, hp: None };
        let mut ultimos = HashMap::new();
        ultimos.insert(1, Quadro { w: 8, h: 8, bgra: vec![200; 256] });
        ultimos.insert(3, Quadro { w: 8, h: 8, bgra: vec![200; 256] });
        let horas = HashMap::from([(1, "20:40".to_string()), (3, "20:41".to_string())]);
        let motivos = Motivos::from([(2, "o Windows não deixou tirar o print"), (3, "janela minimizada")]);
        let v = pedido_de_print(&[j(1, "MU 1"), j(2, "MU 2"), j(3, "MU 3")], &ultimos, &horas, &motivos);
        assert_eq!(v.len(), 3);
        assert!(v[0]["foto"].as_str().is_some_and(|f| f.len() > 100));
        assert!(v[0].get("antiga").is_none(), "imagem desta volta não é antiga");
        assert_eq!(v[1], json!({ "tipo": "print", "janela": "MU 2", "motivo": "o Windows não deixou tirar o print" }));
        assert_eq!((v[2]["motivo"].as_str(), v[2]["antiga"].as_str()), (Some("janela minimizada"), Some("20:41")));
        assert!(v[2]["foto"].is_string());
        assert_eq!(pedido_de_print(&[], &ultimos, &horas, &motivos), vec![json!({ "tipo": "print" })]);
    }
}
