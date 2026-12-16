//! Junta combo, poções, atalhos, pausa fora do MU e limitador de teclas.
use crate::combo::{Acao, MotorCombo};
use crate::leitura::Niveis;
use crate::perfil::Config;
use crate::pocoes::MotorPocoes;
use crate::teclas::{casa, casa_ou_mais, parse_gatilho, Codigo, Gatilho, Mods};
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evento {
    Desceu(Codigo, Mods),
    Subiu(Codigo, Mods),
}

#[derive(Debug, Clone, Default)]
pub struct Entrada {
    pub agora_ms: u64,
    pub mu_na_frente: bool,
    pub niveis: Niveis,
    pub eventos: Vec<Evento>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Estado {
    pub combo_ativo: bool,
    pub pocoes_ativas: bool,
    pub perfil_ativo: usize,
    pub pausado: bool,
}

#[derive(Debug, Default)]
pub struct Motor {
    combo: MotorCombo,
    pocoes: MotorPocoes,
    pocoes_ativas: bool,
    pausado: bool,
    perfil_ativo: usize,
    enviadas: VecDeque<u64>,
}

fn gat(s: &str) -> Option<Gatilho> {
    if s.trim().is_empty() {
        None
    } else {
        parse_gatilho(s).ok()
    }
}

impl Motor {
    pub fn new() -> Motor {
        Motor::default()
    }

    pub fn estado(&self) -> Estado {
        Estado {
            combo_ativo: self.combo.ativo(),
            pocoes_ativas: self.pocoes_ativas,
            perfil_ativo: self.perfil_ativo,
            pausado: self.pausado,
        }
    }

    /// Um passo do motor (chamado a cada ~10 ms). Devolve o que apertar agora, na ordem.
    pub fn passo(&mut self, cfg: &mut Config, e: &Entrada) -> Vec<Acao> {
        if cfg.perfil_ativo >= cfg.perfis.len() {
            cfg.perfil_ativo = 0;
        }
        self.perfil_ativo = cfg.perfil_ativo;
        let agora = e.agora_ms;

        // A parada geral vale sempre: com o MU na frente ou não, com Ctrl/Shift apertado ou não.
        let parar = gat(&cfg.perfil().atalhos.parar_tudo);
        for ev in &e.eventos {
            if let Evento::Desceu(c, m) = ev {
                if parar.as_ref().is_some_and(|g| casa_ou_mais(g, *c, *m)) {
                    self.combo.parar();
                    self.pocoes_ativas = false;
                }
            }
        }

        if !e.mu_na_frente {
            // Fora do MU: para o combo (precisa novo aperto ao voltar) e não faz nada.
            self.pausado = true;
            self.combo.parar();
            return vec![];
        }
        self.pausado = false;

        for ev in &e.eventos {
            self.tratar_evento(cfg, *ev, agora);
        }

        // Só pergunta ao combo/poções quando há vaga no limitador, para não pular passos.
        let max = cfg.max_teclas_por_seg.max(1) as usize;
        self.limpar_janela(agora);
        let perfil = cfg.perfil();
        let mut acoes = vec![];
        if self.pocoes_ativas && self.enviadas.len() < max {
            if let Some(t) = self.pocoes.decidir(&perfil.pocoes, agora, &e.niveis) {
                self.enviadas.push_back(agora);
                acoes.push(Acao::Tecla(t));
            }
        }
        if self.enviadas.len() < max {
            if let Some(a) = self.combo.tick(&perfil.combo, agora) {
                self.enviadas.push_back(agora);
                acoes.push(a);
            }
        }
        acoes
    }

    fn tratar_evento(&mut self, cfg: &mut Config, ev: Evento, agora: u64) {
        let p = cfg.perfil();
        let combo_g = gat(&p.combo.gatilho);
        let modo = p.combo.modo;
        match ev {
            Evento::Desceu(c, m) => {
                if gat(&p.atalhos.parar_tudo).is_some_and(|g| casa_ou_mais(&g, c, m)) {
                    self.combo.parar();
                    self.pocoes_ativas = false;
                } else if gat(&p.atalhos.proximo_perfil).is_some_and(|g| casa(&g, c, m)) {
                    cfg.perfil_ativo = (cfg.perfil_ativo + 1) % cfg.perfis.len();
                    self.perfil_ativo = cfg.perfil_ativo;
                    self.combo.parar();
                    self.pocoes.zerar();
                } else if gat(&p.pocoes.gatilho).is_some_and(|g| casa(&g, c, m)) {
                    self.pocoes_ativas = !self.pocoes_ativas;
                    self.pocoes.zerar();
                } else if combo_g.is_some_and(|g| casa(&g, c, m)) {
                    self.combo.gatilho(modo, true, agora);
                }
            }
            Evento::Subiu(c, _) => {
                // Ao soltar, os modificadores podem já ter sido soltos: compara só o código.
                if combo_g.is_some_and(|g| g.codigo == c) {
                    self.combo.gatilho(modo, false, agora);
                }
            }
        }
    }

    fn limpar_janela(&mut self, agora: u64) {
        while let Some(&t) = self.enviadas.front() {
            if agora.saturating_sub(t) >= 1000 {
                self.enviadas.pop_front();
            } else {
                break;
            }
        }
    }
}
