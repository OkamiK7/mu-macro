//! Thread do motor: lê a janela, a tela e os atalhos, decide e aperta.
use crate::win::captura::{self, Quadro};
use crate::win::{entrada, ganchos, janela};
use mu_macro_core::combo::Acao;
use mu_macro_core::leitura::{nivel, pontos_barra, Niveis};
use mu_macro_core::motor::{Entrada, Estado, Motor};
use mu_macro_core::perfil::{salvar, Calibracao, Config, Recurso};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

const PASSO_MS: u64 = 10;
const LEITURA_MS: u64 = 50;
const EMITIR_MS: u64 = 250;
/// De quanto em quanto tempo guardar um print inteiro do MU para a tela de calibração.
const PRINT_MS: u64 = 1500;

/// `%APPDATA%\MU Macro\config.json`
pub fn caminho_config() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")).join("MU Macro").join("config.json")
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct EstadoUi {
    pub estado: Estado,
    pub niveis: Niveis,
    pub mu_encontrado: bool,
    pub aviso_admin: bool,
}

/// O que a thread do motor divide com os comandos.
#[derive(Clone, Default)]
pub struct Servico {
    pub cfg: Arc<Mutex<Config>>,
    pub ui: Arc<Mutex<EstadoUi>>,
    /// Último print tirado enquanto o MU estava na frente (para a tela de calibração).
    pub ultimo_quadro: Arc<Mutex<Option<Quadro>>>,
    /// O print que está na aba Calibrar: a marcação do número usa este, não um mais novo.
    pub quadro_calibracao: Arc<Mutex<Option<Quadro>>>,
}

/// Lê HP, SD e Mana das barras calibradas para o tamanho do quadro.
/// Retângulo (x, y, largura, altura), dentro da área cliente, que cobre todas as barras
/// calibradas com 1 px de folga para a média 3x3. Assim só esse pedaço é copiado da tela.
pub fn recorte_das_barras(cal: &Calibracao, w: u32, h: u32) -> Option<(u32, u32, u32, u32)> {
    let pts: Vec<(u32, u32)> = cal.barras.iter().flat_map(|b| pontos_barra(b, w, h)).collect();
    let x0 = pts.iter().map(|p| p.0).min()?.saturating_sub(1);
    let y0 = pts.iter().map(|p| p.1).min()?.saturating_sub(1);
    let x1 = (pts.iter().map(|p| p.0).max()? + 1).min(w.saturating_sub(1));
    let y1 = (pts.iter().map(|p| p.1).max()? + 1).min(h.saturating_sub(1));
    Some((x0, y0, x1 - x0 + 1, y1 - y0 + 1))
}

/// Lê HP, SD e Mana. `q` é um pedaço da área cliente que começa em `origem`; `tam` é o
/// tamanho da área cliente inteira, que escolhe a calibração.
pub fn niveis_de(q: &Quadro, origem: (u32, u32), tam: (u32, u32), cal: Option<&Calibracao>) -> Niveis {
    let mut n = Niveis::default();
    let Some(cal) = cal else { return n };
    if cal.largura != tam.0 || cal.altura != tam.1 {
        return n;
    }
    for b in &cal.barras {
        let pts: Option<Vec<(u32, u32)>> = pontos_barra(b, tam.0, tam.1)
            .into_iter()
            .map(|(x, y)| {
                let (x, y) = (x.checked_sub(origem.0)?, y.checked_sub(origem.1)?);
                (x < q.w && y < q.h).then_some((x, y))
            })
            .collect();
        let v = pts.and_then(|p| nivel(&captura::amostrar(q, &p)));
        match b.recurso {
            Recurso::Hp => n.hp = v,
            Recurso::Sd => n.sd = v,
            Recurso::Mana => n.mana = v,
        }
    }
    n
}

/// Abre os ganchos e a thread do motor.
pub fn iniciar(app: AppHandle, s: Servico) {
    let (tx, rx) = mpsc::channel();
    ganchos::iniciar(tx);
    std::thread::spawn(move || {
        let inicio = Instant::now();
        let mut motor = Motor::new();
        let mut niveis = Niveis::default();
        let mut ultima_leitura = 0u64;
        let mut ultimo_emitido = 0u64;
        let mut ultimo_print = 0u64;
        let mut admin_cache: Option<(u32, bool)> = None;
        let mut perfil_antes: Option<usize> = None;
        loop {
            std::thread::sleep(Duration::from_millis(PASSO_MS));
            let agora = inicio.elapsed().as_millis() as u64;
            let eventos: Vec<_> = rx.try_iter().collect();
            let filtro = s.cfg.lock().map(|c| c.janela.clone()).unwrap_or_default();
            let mu = janela::da_frente().filter(|j| janela::eh_mu(j, &filtro));

            if let Some(j) = &mu {
                let (_, _, cw, ch) = j.cliente;
                if agora.saturating_sub(ultima_leitura) >= LEITURA_MS {
                    ultima_leitura = agora;
                    let cal = s.cfg.lock().unwrap().calibracao_para(cw, ch).cloned();
                    niveis = match cal.as_ref().and_then(|c| recorte_das_barras(c, cw, ch)) {
                        Some(r) => match captura::capturar(j, r) {
                            Some(q) => niveis_de(&q, (r.0, r.1), (cw, ch), cal.as_ref()),
                            None => Niveis::default(),
                        },
                        None => Niveis::default(),
                    };
                }
                if agora.saturating_sub(ultimo_print) >= PRINT_MS {
                    ultimo_print = agora;
                    if let Some(q) = captura::capturar(j, (0, 0, cw, ch)) {
                        if let Ok(mut u) = s.ultimo_quadro.lock() {
                            *u = Some(q);
                        }
                    }
                }
                if admin_cache.map(|(pid, _)| pid) != Some(j.pid) {
                    let aviso = janela::processo_eh_admin(j.pid) == Some(true) && !janela::eu_sou_admin();
                    admin_cache = Some((j.pid, aviso));
                }
            } else {
                niveis = Niveis::default();
            }

            let entrada = Entrada { agora_ms: agora, mu_na_frente: mu.is_some(), niveis, eventos };
            let (acoes, segurar, estado) = {
                let mut c = s.cfg.lock().unwrap();
                let acoes = motor.passo(&mut c, &entrada);
                let estado = motor.estado();
                if perfil_antes.is_some() && perfil_antes != Some(c.perfil_ativo) {
                    let _ = salvar(&caminho_config(), &c);
                }
                perfil_antes = Some(c.perfil_ativo);
                (acoes, c.segurar_tecla_ms, estado)
            };
            for a in acoes {
                let _ = match a {
                    Acao::Tecla(t) => entrada::apertar(&t, segurar),
                    Acao::Clique(b) => entrada::clicar(b, segurar),
                };
            }

            let ui = EstadoUi {
                estado,
                niveis,
                mu_encontrado: mu.is_some(),
                aviso_admin: mu.is_some() && admin_cache.map(|(_, a)| a).unwrap_or(false),
            };
            let mudou = s.ui.lock().map(|u| *u != ui).unwrap_or(true);
            if mudou || agora.saturating_sub(ultimo_emitido) >= EMITIR_MS {
                ultimo_emitido = agora;
                if let Ok(mut u) = s.ui.lock() {
                    *u = ui.clone();
                }
                let _ = app.emit("estado", ui);
            }
        }
    });
}

#[cfg(test)]
mod testes {
    use super::*;
    use mu_macro_core::perfil::{Barra, Recurso};

    fn vermelho(w: u32, h: u32) -> Quadro {
        let mut bgra = vec![0u8; (w * h * 4) as usize];
        for px in bgra.chunks_exact_mut(4) {
            px.copy_from_slice(&[20, 20, 220, 255]);
        }
        Quadro { w, h, bgra }
    }

    #[test]
    fn sem_calibracao_nao_le_nada() {
        assert_eq!(niveis_de(&vermelho(100, 100), (0, 0), (100, 100), None), Niveis::default());
    }

    #[test]
    fn barra_calibrada_toda_vermelha_esta_cheia() {
        let cal = Calibracao {
            largura: 100,
            altura: 100,
            barras: vec![Barra { recurso: Recurso::Hp, topo: (0.5, 0.2), fundo: (0.5, 0.8) }],
        };
        let n = niveis_de(&vermelho(100, 100), (0, 0), (100, 100), Some(&cal));
        assert_eq!(n.hp, Some(1.0));
        assert_eq!(n.sd, None);
        assert_eq!(n.mana, None);
    }

    fn cal_hp() -> Calibracao {
        Calibracao {
            largura: 100,
            altura: 100,
            barras: vec![Barra { recurso: Recurso::Hp, topo: (0.5, 0.2), fundo: (0.5, 0.8) }],
        }
    }

    #[test]
    fn recorte_so_pega_as_barras() {
        let (x, y, w, h) = recorte_das_barras(&cal_hp(), 100, 100).unwrap();
        assert!(x <= 50 && x + w > 50, "x={x} w={w}");
        assert!(y <= 20 && y + h > 80, "y={y} h={h}");
        assert!(w <= 4 && h <= 66, "w={w} h={h}");
    }

    #[test]
    fn le_do_recorte() {
        let cal = cal_hp();
        let (x, y, w, h) = recorte_das_barras(&cal, 100, 100).unwrap();
        let n = niveis_de(&vermelho(w, h), (x, y), (100, 100), Some(&cal));
        assert_eq!(n.hp, Some(1.0));
    }

    #[test]
    fn sem_barras_sem_recorte() {
        let cal = Calibracao { largura: 100, altura: 100, barras: vec![] };
        assert_eq!(recorte_das_barras(&cal, 100, 100), None);
    }
}
