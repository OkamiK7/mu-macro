//! Quanto está cheia uma bola/barra (HP, SD, Mana), a partir de cores amostradas numa linha.
use crate::perfil::{Barra, Recurso};
use serde::{Deserialize, Serialize};

pub type Rgb = (u8, u8, u8);

pub const AMOSTRAS: usize = 24;

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Niveis {
    pub hp: Option<f32>,
    pub sd: Option<f32>,
    pub mana: Option<f32>,
}

impl Niveis {
    pub fn de(&self, r: Recurso) -> Option<f32> {
        match r {
            Recurso::Hp => self.hp,
            Recurso::Sd => self.sd,
            Recurso::Mana => self.mana,
        }
    }
}

fn faixa(c: Rgb) -> (u8, u8) {
    let mx = c.0.max(c.1).max(c.2);
    let mn = c.0.min(c.1).min(c.2);
    (mx, mn)
}

/// Líquido da barra: cor forte.
fn cor_viva(c: Rgb) -> bool {
    let (mx, mn) = faixa(c);
    mx >= 70 && mx - mn >= 50
}

/// Número branco por cima da bola: não conta nem como cheio nem como vazio.
fn cor_branca(c: Rgb) -> bool {
    let (mx, mn) = faixa(c);
    mn >= 170 && mx - mn < 45
}

/// Fração cheia, de 0 a 1. `None` quando não dá para confiar na leitura
/// (captura preta, muita coisa branca por cima, nada amostrado).
pub fn nivel(amostras: &[Rgb]) -> Option<f32> {
    if amostras.is_empty() || amostras.iter().all(|&c| faixa(c).0 < 30) {
        return None;
    }
    let validas: Vec<Rgb> = amostras.iter().copied().filter(|&c| !cor_branca(c)).collect();
    if validas.len() * 2 < amostras.len() {
        return None;
    }
    let vivas = validas.iter().filter(|&&c| cor_viva(c)).count();
    Some(vivas as f32 / validas.len() as f32)
}

/// `AMOSTRAS` pontos do fundo (índice 0) ao topo, em pixels, presos dentro da imagem.
pub fn pontos_barra(b: &Barra, w: u32, h: u32) -> Vec<(u32, u32)> {
    let para_px = |v: f32, lim: u32| -> u32 {
        let max = lim.saturating_sub(1) as f32;
        (v * lim as f32).round().clamp(0.0, max) as u32
    };
    (0..AMOSTRAS)
        .map(|k| {
            let t = k as f32 / (AMOSTRAS - 1) as f32;
            let x = b.fundo.0 + (b.topo.0 - b.fundo.0) * t;
            let y = b.fundo.1 + (b.topo.1 - b.fundo.1) * t;
            (para_px(x, w), para_px(y, h))
        })
        .collect()
}
