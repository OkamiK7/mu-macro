//! Todas as janelas do MU abertas, mesmo atrás de outras, para a vigia de desconexão.
//! Só lê: título, se está minimizada e a imagem (para o retrato da vigia e os prints). Não manda tecla nenhuma.
use super::captura::Quadro;
use std::collections::HashMap;

/// Imagem inteira de cada janela vista neste passo, pelo identificador da janela.
pub type Quadros = HashMap<isize, Quadro>;

#[cfg(not(windows))]
use mu_macro_core::{
    perfil::{Calibracao, FiltroJanela, NumeroHp},
    vigia::Visto,
};

#[cfg(not(windows))]
pub fn listar(_f: &FiltroJanela, _num: Option<&NumeroHp>, _cal: &[Calibracao]) -> (Vec<Visto>, Quadros) {
    (vec![], Quadros::new())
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
    use super::super::captura::amostrar;
    use super::{Quadro, Quadros};
    use mu_macro_core::leitura::{hp_do_cristal, pontos_barra};
    use mu_macro_core::perfil::{Calibracao, Recurso};
    use mu_macro_core::numeros::{ler, recortar, Recorte};
    use mu_macro_core::perfil::{FiltroJanela, NumeroHp};
    use mu_macro_core::vigia::{retrato, Visto, RETRATO_H, RETRATO_W};
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT};
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClientRect, GetWindowTextW, GetWindowThreadProcessId, IsHungAppWindow, IsIconic,
        IsWindow, IsWindowVisible,
    };

    /// Janela do jogo tem pelo menos 800x600; menor que isso é splash do antivírus/anti-hack ou aviso.
    const MENOR_JANELA: (i32, i32) = (640, 480);

    /// Pede ao Windows para desenhar até janelas de jogo (DirectX) no bitmap.
    const PW_RENDERFULLCONTENT: u32 = 2;

    unsafe extern "system" fn juntar(hwnd: HWND, lp: LPARAM) -> BOOL {
        let lista = &mut *(lp.0 as *mut Vec<HWND>);
        lista.push(hwnd);
        BOOL(1)
    }

    pub fn listar(f: &FiltroJanela, num: Option<&NumeroHp>, cal: &[Calibracao]) -> (Vec<Visto>, Quadros) {
        let mut todas: Vec<HWND> = vec![];
        unsafe {
            let _ = EnumWindows(Some(juntar), LPARAM(&mut todas as *mut _ as isize));
        }
        let mut saida = vec![];
        let mut quadros = Quadros::new();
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
                let mut r = RECT::default();
                if !minimizada
                    && GetClientRect(hwnd, &mut r).is_ok()
                    && (r.right - r.left < MENOR_JANELA.0 || r.bottom - r.top < MENOR_JANELA.1)
                {
                    continue;
                }
                // PrintWindow espera a janela responder; num MU travado ("Não respondendo") ele
                // prenderia a vigia inteira. Janela travada entra com um retrato fixo, e a vigia
                // avisa "tela parada" depois do tempo escolhido.
                let (retrato, hp) = if minimizada {
                    (None, None)
                } else if IsHungAppWindow(hwnd).as_bool() {
                    (Some(vec![0u8; (RETRATO_W * RETRATO_H) as usize]), None)
                } else {
                    match retratar(hwnd, num, cal) {
                        Some((r, hp, q)) => {
                            quadros.insert(hwnd.0 as isize, q);
                            (Some(r), hp)
                        }
                        None => (None, None),
                    }
                };
                saida.push(Visto { hwnd: hwnd.0 as isize, titulo, minimizada, retrato, hp });
            }
        }
        (saida, quadros)
    }

    pub fn existe(hwnd: isize) -> bool {
        unsafe { IsWindow(HWND(hwnd as *mut _)).as_bool() }
    }

    /// Desenha a área cliente da janela num bitmap (funciona atrás de outras janelas),
    /// reduz para o retrato cinza da vigia e, com o HP calibrado para esse tamanho, lê o HP.
    /// Devolve também a imagem inteira, para os prints dos alertas.
    unsafe fn retratar(hwnd: HWND, num: Option<&NumeroHp>, cal: &[Calibracao]) -> Option<(Vec<u8>, Option<u32>, Quadro)> {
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
        let q = Quadro { w, h, bgra };
        let c = cal.iter().find(|c| c.largura == w && c.altura == h);
        let barra = |r: Recurso| c.and_then(|c| c.barras.iter().find(|b| b.recurso == r));
        // Com o cristal de HP calibrado, a morte é o cristal vazio (como o MU Alerta antigo);
        // sem ele, o número do HP lido na tela.
        let hp = match barra(Recurso::Hp) {
            Some(b) => hp_do_cristal(&amostrar(&q, &pontos_barra(b, w, h))),
            None => num.filter(|n| n.largura == w && n.altura == h).and_then(|n| {
                let (rec, rw, rh) = recortar(&q.bgra, w, h, n.regiao?);
                ler(&Recorte { bgra: &rec, w: rw, h: rh }, &n.digitos)
            }),
        };
        Some((retrato(&q.bgra, w, h), hp, q))
    }
}

#[cfg(all(test, not(windows)))]
mod testes {
    use super::*;

    #[test]
    fn fora_do_windows_nao_ve_nada() {
        let f = FiltroJanela { exe_contem: "main.exe".into(), titulo_contem: "MU".into() };
        assert!(listar(&f, None, &[]).0.is_empty());
        assert!(!existe(1));
    }
}
