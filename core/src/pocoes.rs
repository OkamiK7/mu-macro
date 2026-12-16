//! Decide qual poção tomar agora, se alguma.
use crate::leitura::Niveis;
use crate::perfil::{Pocoes, Recurso, RegraPocao};
use std::collections::{HashMap, VecDeque};

/// Janela em que uma queda de HP conta como "brusca".
pub const JANELA_QUEDA_MS: u64 = 300;

#[derive(Debug, Default)]
pub struct MotorPocoes {
    ultimo_uso: HashMap<Recurso, u64>,
    historico_hp: VecDeque<(u64, f32)>,
}

impl MotorPocoes {
    /// Devolve a tecla da poção a apertar agora (no máximo uma) e marca o uso.
    pub fn decidir(&mut self, cfg: &Pocoes, agora_ms: u64, niveis: &Niveis) -> Option<String> {
        let queda = self.queda_brusca(cfg, agora_ms, niveis.hp);
        let mut ordem: Vec<&RegraPocao> = cfg.regras.iter().collect();
        if queda {
            ordem.sort_by_key(|r| r.recurso != Recurso::Hp);
        }
        for r in ordem {
            if !r.ligado || r.tecla.trim().is_empty() {
                continue;
            }
            let Some(nivel) = niveis.de(r.recurso) else { continue };
            if nivel * 100.0 >= r.limite_pct as f32 {
                continue;
            }
            let pronta = match self.ultimo_uso.get(&r.recurso) {
                None => true,
                Some(&t) => agora_ms.saturating_sub(t) >= r.espera_min_ms as u64,
            };
            if !pronta {
                continue;
            }
            self.ultimo_uso.insert(r.recurso, agora_ms);
            return Some(r.tecla.trim().to_string());
        }
        None
    }

    /// Esquece os usos e a última leitura (ao ligar/desligar ou trocar de perfil).
    pub fn zerar(&mut self) {
        self.ultimo_uso.clear();
        self.historico_hp.clear();
    }

    /// O HP caiu `queda_brusca_pct` pontos ou mais em relação ao maior valor dos últimos 300 ms?
    fn queda_brusca(&mut self, cfg: &Pocoes, agora: u64, hp: Option<f32>) -> bool {
        let Some(hp) = hp else { return false };
        while let Some(&(t, _)) = self.historico_hp.front() {
            if agora.saturating_sub(t) > JANELA_QUEDA_MS {
                self.historico_hp.pop_front();
            } else {
                break;
            }
        }
        let maior = self.historico_hp.iter().map(|&(_, v)| v).fold(f32::MIN, f32::max);
        self.historico_hp.push_back((agora, hp));
        cfg.queda_brusca_pct > 0 && maior > f32::MIN && (maior - hp) * 100.0 >= cfg.queda_brusca_pct as f32
    }
}
