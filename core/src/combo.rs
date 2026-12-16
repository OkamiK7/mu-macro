//! Sequência de skills: o que apertar agora no combo.
use crate::perfil::{Botao, Combo, ModoCombo, Passo};

#[derive(Debug, Clone, PartialEq)]
pub enum Acao {
    Tecla(String),
    Clique(Botao),
}

#[derive(Debug, Default)]
pub struct MotorCombo {
    ativo: bool,
    indice: usize,
    proximo_em: u64,
}

impl MotorCombo {
    /// Botão/tecla do combo desceu ou subiu.
    pub fn gatilho(&mut self, modo: ModoCombo, desceu: bool, agora_ms: u64) {
        let ligar = match modo {
            ModoCombo::Segurar => desceu,
            ModoCombo::Alternar if desceu => !self.ativo,
            ModoCombo::Alternar => return,
        };
        if ligar && !self.ativo {
            self.indice = 0;
            self.proximo_em = agora_ms;
        }
        self.ativo = ligar;
    }

    pub fn parar(&mut self) {
        self.ativo = false;
    }

    pub fn ativo(&self) -> bool {
        self.ativo
    }

    /// Ação a fazer agora, se for a hora de algum passo.
    pub fn tick(&mut self, combo: &Combo, agora_ms: u64) -> Option<Acao> {
        if !self.ativo {
            return None;
        }
        if combo.passos.is_empty() {
            self.ativo = false;
            return None;
        }
        // Passa por no máximo uma volta de passos "Esperar" seguidos.
        for _ in 0..combo.passos.len() {
            if agora_ms < self.proximo_em {
                return None;
            }
            let i = self.indice % combo.passos.len();
            self.indice = (i + 1) % combo.passos.len();
            match &combo.passos[i] {
                Passo::Tecla { tecla, espera_ms } => {
                    self.proximo_em = agora_ms + *espera_ms as u64;
                    return Some(Acao::Tecla(tecla.clone()));
                }
                Passo::Clique { botao, espera_ms } => {
                    self.proximo_em = agora_ms + *espera_ms as u64;
                    return Some(Acao::Clique(*botao));
                }
                Passo::Esperar { ms } => {
                    self.proximo_em = agora_ms + *ms as u64;
                }
            }
        }
        None
    }
}
