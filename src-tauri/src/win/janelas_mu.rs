//! Todas as janelas do MU abertas, mesmo atrás de outras, para a vigia de desconexão.
//! Só lê: título, se está minimizada e um retrato pequeno da imagem. Não manda tecla nenhuma.
#[cfg(not(windows))]
use mu_macro_core::{perfil::FiltroJanela, vigia::Visto};

#[cfg(not(windows))]
pub fn listar(_f: &FiltroJanela) -> Vec<Visto> {
    vec![]
}

#[cfg(not(windows))]
pub fn existe(_hwnd: isize) -> bool {
    false
}

#[cfg(windows)]
pub use sistema::*;

#[cfg(windows)]
mod sistema {
    use super::super::janela::{eh_mu_vigia, nome_exe, InfoJanela};
    use mu_macro_core::perfil::FiltroJanela;
    use mu_macro_core::vigia::{retrato, Visto, RETRATO_H, RETRATO_W};
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClientRect, GetWindowTextW, GetWindowThreadProcessId, IsHungAppWindow, IsIconic,
        IsWindow, IsWindowVisible,
    };

    /// Pede ao Windows para desenhar até janelas de jogo (DirectX) no bitmap.
    const PW_RENDERFULLCONTENT: u32 = 2;

    unsafe extern "system" fn juntar(hwnd: HWND, lp: LPARAM) -> BOOL {
        let lista = &mut *(lp.0 as *mut Vec<HWND>);
        lista.push(hwnd);
        BOOL(1)
    }

    pub fn listar(f: &FiltroJanela) -> Vec<Visto> {
        let mut todas: Vec<HWND> = vec![];
        unsafe {
            let _ = EnumWindows(Some(juntar), LPARAM(&mut todas as *mut _ as isize));
        }
        let mut saida = vec![];
        for hwnd in todas {
            unsafe {
                if !IsWindowVisible(hwnd).as_bool() {
                    continue;
                }
                let mut buf = [0u16; 512];
                let n = GetWindowTextW(hwnd, &mut buf);
                let titulo = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
                let mut pid = 0u32;
                GetWindowThreadProcessId(hwnd, Some(&mut pid));
                if pid == GetCurrentProcessId() {
                    continue;
                }
                let exe = nome_exe(pid).unwrap_or_default();
                let info = InfoJanela { hwnd: hwnd.0 as isize, pid, exe, titulo: titulo.clone(), ..Default::default() };
                if !eh_mu_vigia(&info, f) {
                    continue;
                }
                let minimizada = IsIconic(hwnd).as_bool();
                // PrintWindow espera a janela responder; num MU travado ("Não respondendo") ele
                // prenderia a vigia inteira. Janela travada entra com um retrato fixo, e a vigia
                // avisa "tela parada" depois do tempo escolhido.
                let retrato = if minimizada {
                    None
                } else if IsHungAppWindow(hwnd).as_bool() {
                    Some(vec![0u8; (RETRATO_W * RETRATO_H) as usize])
                } else {
                    retratar(hwnd)
                };
                saida.push(Visto { hwnd: hwnd.0 as isize, titulo, minimizada, retrato });
            }
        }
        saida
    }

    pub fn existe(hwnd: isize) -> bool {
        unsafe { IsWindow(HWND(hwnd as *mut _)).as_bool() }
    }

    /// Desenha a área cliente da janela num bitmap (funciona atrás de outras janelas)
    /// e reduz para o retrato cinza da vigia.
    unsafe fn retratar(hwnd: HWND) -> Option<Vec<u8>> {
        let mut r = RECT::default();
        GetClientRect(hwnd, &mut r).ok()?;
        let (w, h) = ((r.right - r.left).max(0) as u32, (r.bottom - r.top).max(0) as u32);
        if w == 0 || h == 0 {
            return None;
        }
        let janela_dc = GetDC(hwnd);
        let mem = CreateCompatibleDC(janela_dc);
        let bmp = CreateCompatibleBitmap(janela_dc, w as i32, h as i32);
        let antigo = SelectObject(mem, bmp);
        let ok = PrintWindow(hwnd, mem, PRINT_WINDOW_FLAGS(PW_RENDERFULLCONTENT | 1)).as_bool();
        SelectObject(mem, antigo);
        let mut info_bmp = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w as i32,
                biHeight: -(h as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bgra = vec![0u8; (w * h * 4) as usize];
        let linhas = if ok {
            GetDIBits(mem, bmp, 0, h, Some(bgra.as_mut_ptr() as *mut _), &mut info_bmp, DIB_RGB_COLORS)
        } else {
            0
        };
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(mem);
        ReleaseDC(hwnd, janela_dc);
        if linhas == 0 {
            return None;
        }
        Some(retrato(&bgra, w, h))
    }
}

#[cfg(all(test, not(windows)))]
mod testes {
    use super::*;

    #[test]
    fn fora_do_windows_nao_ve_nada() {
        let f = FiltroJanela { exe_contem: "main.exe".into(), titulo_contem: "MU".into() };
        assert!(listar(&f).is_empty());
        assert!(!existe(1));
    }
}
