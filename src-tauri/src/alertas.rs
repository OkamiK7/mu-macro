//! Thread da vigia: olha todas as janelas do MU, avisa o servidor e manda sinal de vida.
//! Só lê as janelas; quem aperta tecla é o motor, e só no MU da frente.
use crate::nuvem::{Fila, Nuvem, Resultado};
use crate::servico::caminho_config;
use crate::win::janelas_mu;
use mu_macro_core::perfil::Config;
use mu_macro_core::vigia::{EstadoJanela, EventoVigia, Vigia};
use serde::Serialize;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

/// 2 s: a morte dura pouco na tela antes de o personagem voltar na cidade.
const PASSO: Duration = Duration::from_secs(2);
const SINAL_MS: u64 = 2 * 60_000;
/// Enquanto o Telegram não está ligado, pergunta ao servidor com mais frequência.
const CONFERIR_LIGACAO_MS: u64 = 15_000;
const CADASTRO_DE_NOVO_MS: u64 = 60_000;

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

/// O evento no formato que o servidor espera em `POST /eventos`.
pub fn evento_para_json(ev: &EventoVigia) -> Value {
    match ev {
        EventoVigia::JanelaFechada { nome } => json!({ "tipo": "janela_fechada", "janela": nome }),
        EventoVigia::TelaParada { nome, minutos } => json!({ "tipo": "tela_parada", "janela": nome, "minutos": minutos }),
        EventoVigia::Morreu { nome } => json!({ "tipo": "morreu", "janela": nome }),
    }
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
        loop {
            let agora = inicio.elapsed().as_millis() as u64;
            let (al, filtro, nome, num_hp) = {
                let c = cfg.lock().unwrap();
                (c.alertas.clone(), c.janela.clone(), nome_do_pc(&c), c.numero_hp.clone())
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
                let vistos = janelas_mu::listar(&filtro, num_hp.as_ref());
                for ev in vigia.passo(agora, &vistos, janelas_mu::existe, al.minutos_parada) {
                    fila.por(evento_para_json(&ev));
                }
                st.janelas = vigia.estado();
            } else {
                vigia = Vigia::new();
                st.janelas = vec![];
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
                        Ok(eu) => st.telegram_ligado = Some(eu.telegram_ligado),
                        Err(e) if e == "nao_autorizado" => cadastrado = false,
                        Err(_) => {}
                    }
                }
                fila.esvaziar(|v| nuvem.evento(v));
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
            evento_para_json(&EventoVigia::JanelaFechada { nome: "MU 1".into() }),
            json!({ "tipo": "janela_fechada", "janela": "MU 1" })
        );
        assert_eq!(
            evento_para_json(&EventoVigia::TelaParada { nome: "MU 2".into(), minutos: 3 }),
            json!({ "tipo": "tela_parada", "janela": "MU 2", "minutos": 3 })
        );
        assert_eq!(
            evento_para_json(&EventoVigia::Morreu { nome: "MU 3".into() }),
            json!({ "tipo": "morreu", "janela": "MU 3" })
        );
    }
}
