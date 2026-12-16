//! Escuta teclado e botões laterais do mouse em qualquer janela (ganchos de baixo nível).
//! Nunca bloqueia o evento: o jogo continua recebendo tudo.
use mu_macro_core::motor::Evento;
use std::sync::mpsc::Sender;

#[cfg(not(windows))]
pub fn iniciar(_tx: Sender<Evento>) {}

#[cfg(windows)]
pub use sistema::iniciar;

#[cfg(windows)]
mod sistema {
    use super::*;
    use mu_macro_core::teclas::{Codigo, Mods};
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};
    use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows::Win32::UI::WindowsAndMessaging::*;

    struct Ganchos {
        tx: Sender<Evento>,
        apertados: HashSet<Codigo>,
    }

    static ESTADO: OnceLock<Mutex<Ganchos>> = OnceLock::new();

    fn mods() -> Mods {
        let baixo = |vk: i32| unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 };
        Mods { ctrl: baixo(0x11), alt: baixo(0x12), shift: baixo(0x10) }
    }

    /// Manda Desceu só na primeira descida (sem repetição automática do teclado) e Subiu ao soltar.
    fn avisar(codigo: Codigo, desceu: bool) {
        if let Some(m) = ESTADO.get() {
            if let Ok(mut g) = m.lock() {
                let ev = if desceu {
                    if !g.apertados.insert(codigo) {
                        return;
                    }
                    Evento::Desceu(codigo, mods())
                } else {
                    g.apertados.remove(&codigo);
                    Evento::Subiu(codigo, mods())
                };
                let _ = g.tx.send(ev);
            }
        }
    }

    unsafe extern "system" fn teclado(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code == HC_ACTION as i32 {
            let k = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
            if (k.flags.0 & LLKHF_INJECTED.0) == 0 {
                let msg = wparam.0 as u32;
                let desceu = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
                let subiu = msg == WM_KEYUP || msg == WM_SYSKEYUP;
                if desceu || subiu {
                    avisar(Codigo::Vk(k.vkCode as u16), desceu);
                }
            }
        }
        CallNextHookEx(None, code, wparam, lparam)
    }

    unsafe extern "system" fn mouse(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if code == HC_ACTION as i32 {
            let m = &*(lparam.0 as *const MSLLHOOKSTRUCT);
            if (m.flags & LLMHF_INJECTED) == 0 {
                let msg = wparam.0 as u32;
                if msg == WM_XBUTTONDOWN || msg == WM_XBUTTONUP {
                    let botao = (m.mouseData >> 16) & 0xFFFF;
                    let codigo = if botao == 1 { Codigo::MouseX1 } else { Codigo::MouseX2 };
                    avisar(codigo, msg == WM_XBUTTONDOWN);
                }
            }
        }
        CallNextHookEx(None, code, wparam, lparam)
    }

    /// Abre a thread dos ganchos. Chamar uma vez.
    pub fn iniciar(tx: Sender<Evento>) {
        if ESTADO.set(Mutex::new(Ganchos { tx, apertados: HashSet::new() })).is_err() {
            return;
        }
        std::thread::spawn(|| unsafe {
            let modulo = GetModuleHandleW(None).ok();
            let inst = modulo.map(|m| windows::Win32::Foundation::HINSTANCE(m.0)).unwrap_or_default();
            let _k = SetWindowsHookExW(WH_KEYBOARD_LL, Some(teclado), inst, 0);
            let _m = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), inst, 0);
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
    }
}
