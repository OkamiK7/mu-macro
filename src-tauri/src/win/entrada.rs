//! Aperta teclas e clica como o teclado/mouse físico (SendInput com scancode).
use mu_macro_core::perfil::Botao;

#[cfg(not(windows))]
pub fn apertar(_nome_tecla: &str, _segurar_ms: u32) -> Result<(), String> {
    Err("só funciona no Windows".into())
}
#[cfg(not(windows))]
pub fn clicar(_b: Botao, _segurar_ms: u32) -> Result<(), String> {
    Err("só funciona no Windows".into())
}

#[cfg(windows)]
pub use sistema::*;

#[cfg(windows)]
mod sistema {
    use super::Botao;
    use mu_macro_core::teclas::vk;
    use std::{thread, time::Duration};
    use windows::Win32::UI::Input::KeyboardAndMouse::*;

    fn enviar(entradas: &[INPUT]) -> Result<(), String> {
        let n = unsafe { SendInput(entradas, std::mem::size_of::<INPUT>() as i32) };
        if n as usize == entradas.len() {
            Ok(())
        } else {
            Err("O Windows bloqueou a tecla (o MU está como administrador?)".into())
        }
    }

    fn tecla(scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0), wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 },
            },
        }
    }

    fn mouse(flags: MOUSE_EVENT_FLAGS) -> INPUT {
        INPUT {
            r#type: INPUT_MOUSE,
            Anonymous: INPUT_0 {
                mi: MOUSEINPUT { dx: 0, dy: 0, mouseData: 0, dwFlags: flags, time: 0, dwExtraInfo: 0 },
            },
        }
    }

    /// Desce, espera `segurar_ms` e sobe. A subida é enviada sempre, mesmo se a descida falhar.
    pub fn apertar(nome_tecla: &str, segurar_ms: u32) -> Result<(), String> {
        let codigo = vk(nome_tecla).ok_or_else(|| format!("tecla \"{nome_tecla}\" desconhecida"))?;
        let scan = unsafe { MapVirtualKeyW(codigo as u32, MAPVK_VK_TO_VSC) } as u16;
        if scan == 0 {
            return Err(format!("tecla \"{nome_tecla}\" sem scancode"));
        }
        // Setas, Insert, Delete, Home, End, PageUp e PageDown são teclas "estendidas".
        let estendida = matches!(codigo, 0x21..=0x28 | 0x2D | 0x2E);
        let mut flags = KEYEVENTF_SCANCODE;
        if estendida {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        let desce = enviar(&[tecla(scan, flags)]);
        thread::sleep(Duration::from_millis(segurar_ms as u64));
        let sobe = enviar(&[tecla(scan, flags | KEYEVENTF_KEYUP)]);
        desce.and(sobe)
    }

    /// Clica na posição atual do mouse.
    pub fn clicar(b: Botao, segurar_ms: u32) -> Result<(), String> {
        let (d, s) = match b {
            Botao::Esquerdo => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
            Botao::Direito => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
        };
        let desce = enviar(&[mouse(d)]);
        thread::sleep(Duration::from_millis(segurar_ms as u64));
        let sobe = enviar(&[mouse(s)]);
        desce.and(sobe)
    }
}
