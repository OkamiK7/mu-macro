//! Nomes de tecla, gatilhos ("Ctrl+F7", "X1") e como casar um evento com um gatilho.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Mods {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Codigo {
    Vk(u16),
    MouseX1,
    MouseX2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gatilho {
    pub codigo: Codigo,
    pub mods: Mods,
}

/// Código virtual do Windows (VK_*) para um nome de tecla, sem diferenciar maiúsculas.
pub fn vk(nome: &str) -> Option<u16> {
    let n = nome.trim().to_ascii_uppercase();
    let b = n.as_bytes();
    if b.len() == 1 && (b[0].is_ascii_uppercase() || b[0].is_ascii_digit()) {
        return Some(b[0] as u16);
    }
    if let Some(r) = n.strip_prefix('F') {
        if let Ok(k) = r.parse::<u16>() {
            if (1..=24).contains(&k) {
                return Some(0x70 + k - 1);
            }
        }
    }
    if let Some(r) = n.strip_prefix("NUM") {
        if let Ok(k) = r.parse::<u16>() {
            if k <= 9 {
                return Some(0x60 + k);
            }
        }
    }
    Some(match n.as_str() {
        "SPACE" => 0x20,
        "TAB" => 0x09,
        "ENTER" => 0x0D,
        "ESC" => 0x1B,
        "SHIFT" => 0x10,
        "CTRL" => 0x11,
        "ALT" => 0x12,
        "PAUSE" => 0x13,
        "INSERT" => 0x2D,
        "DELETE" => 0x2E,
        "HOME" => 0x24,
        "END" => 0x23,
        "PAGEUP" => 0x21,
        "PAGEDOWN" => 0x22,
        _ => return None,
    })
}

/// Lê "Ctrl+Alt+F7", "X1", "X2", "Q"...
pub fn parse_gatilho(s: &str) -> Result<Gatilho, String> {
    let partes: Vec<&str> = s.split('+').map(|p| p.trim()).collect();
    let (ultima, mods_txt) = partes.split_last().ok_or("atalho vazio")?;
    if ultima.is_empty() {
        return Err(format!("\"{s}\" não é um atalho válido"));
    }
    let mut mods = Mods::default();
    for m in mods_txt {
        match m.to_ascii_lowercase().as_str() {
            "ctrl" => mods.ctrl = true,
            "alt" => mods.alt = true,
            "shift" => mods.shift = true,
            _ => return Err(format!("\"{m}\" não é Ctrl, Alt nem Shift")),
        }
    }
    let codigo = match ultima.to_ascii_uppercase().as_str() {
        "X1" => Codigo::MouseX1,
        "X2" => Codigo::MouseX2,
        _ => Codigo::Vk(vk(ultima).ok_or_else(|| format!("tecla \"{ultima}\" desconhecida"))?),
    };
    Ok(Gatilho { codigo, mods })
}

/// O evento (código + modificadores apertados) dispara este gatilho?
/// Botões do mouse casam sem olhar os modificadores.
pub fn casa(g: &Gatilho, codigo: Codigo, mods: Mods) -> bool {
    if g.codigo != codigo {
        return false;
    }
    match codigo {
        Codigo::MouseX1 | Codigo::MouseX2 => true,
        Codigo::Vk(_) => g.mods == mods,
    }
}

/// Como `casa`, mas aceita modificadores a mais apertados (para a parada geral funcionar
/// mesmo segurando Ctrl ou Shift no jogo).
pub fn casa_ou_mais(g: &Gatilho, codigo: Codigo, mods: Mods) -> bool {
    if g.codigo != codigo {
        return false;
    }
    (!g.mods.ctrl || mods.ctrl) && (!g.mods.alt || mods.alt) && (!g.mods.shift || mods.shift)
}
