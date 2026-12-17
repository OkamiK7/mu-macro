//! Todas as janelas do MU abertas, mesmo atrás de outras, para a vigia de desconexão.
//! Só lê: título, se está minimizada e a imagem (para o retrato da vigia e os prints). Não manda tecla nenhuma.
use super::captura::Quadro;
use std::collections::HashMap;

/// Imagem inteira de cada janela vista neste passo, pelo identificador da janela.
pub type Quadros = HashMap<isize, Quadro>;
/// Por que uma janela ficou sem imagem neste passo (vai na resposta do /print).
pub type Motivos = HashMap<isize, &'static str>;

#[cfg(not(windows))]
use mu_macro_core::{
    perfil::{Calibracao, FiltroJanela, NumeroHp},
    vigia::Visto,
};

#[cfg(not(windows))]
pub fn listar(_f: &FiltroJanela, _num: Option<&NumeroHp>, _cal: &[Calibracao]) -> (Vec<Visto>, Quadros, Motivos) {
    (vec![], Quadros::new(), Motivos::new())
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
    use super::{Motivos, Quadro, Quadros};
    use mu_macro_core::leitura::{hp_do_cristal, pontos_barra};
    use mu_macro_core::perfil::{Calibracao, Recurso};
    use mu_macro_core::numeros::{ler, recortar, Recorte};
    use mu_macro_core::perfil::{FiltroJanela, NumeroHp};
    use mu_macro_core::vigia::{retrato, Visto, RETRATO_H, RETRATO_W};
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM, POINT, RECT};
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetAncestor, GetClientRect, GetWindowTextW, GetWindowThreadProcessId, IsHungAppWindow,
        IsIconic, IsWindow, IsWindowVisible, WindowFromPoint, GA_ROOT,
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

    pub fn listar(f: &FiltroJanela, num: Option<&NumeroHp>, cal: &[Calibracao]) -> (Vec<Visto>, Quadros, Motivos) {
        let mut todas: Vec<HWND> = vec![];
        unsafe {
            let _ = EnumWindows(Some(juntar), LPARAM(&mut todas as *mut _ as isize));
        }
        let mut saida = vec![];
        let mut quadros = Quadros::new();
        let mut motivos = Motivos::new();
        for hwnd in todas {
            unsafe {
                let visivel = IsWindowVisible(hwnd).as_bool();
                let mut buf = [0u16; 512];
                let n = GetWindowTextW(hwnd, &mut buf);
                let titulo = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
                if !visivel && titulo.is_empty() {
                    continue;
                }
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
                // Escondida (o F5 do MU manda a janela para a bandeja) ou pequena demais: fica fora
                // da vigia, mas o /print diz por que a imagem dela é de antes.
                if !visivel {
                    motivos.insert(hwnd.0 as isize, "janela escondida na bandeja (F5)");
                    continue;
                }
                let minimizada = IsIconic(hwnd).as_bool();
                let mut r = RECT::default();
                if !minimizada
                    && GetClientRect(hwnd, &mut r).is_ok()
                    && (r.right - r.left < MENOR_JANELA.0 || r.bottom - r.top < MENOR_JANELA.1)
                {
                    motivos.insert(hwnd.0 as isize, "janela reduzida (menor que 640x480)");
                    continue;
                }
                // PrintWindow espera a janela responder; num MU travado ("Não respondendo") ele
                // prenderia a vigia inteira. Janela travada entra com um retrato fixo, e a vigia
                // avisa "tela parada" depois do tempo escolhido.
                let (retrato, hp) = if minimizada {
                    motivos.insert(hwnd.0 as isize, "janela minimizada");
                    (None, None)
                } else if IsHungAppWindow(hwnd).as_bool() {
                    motivos.insert(hwnd.0 as isize, "MU travado (não respondendo)");
                    (Some(vec![0u8; (RETRATO_W * RETRATO_H) as usize]), None)
                } else {
                    match retratar(hwnd, num, cal) {
                        Ok((r, hp, q)) => {
                            quadros.insert(hwnd.0 as isize, q);
                            (Some(r), hp)
                        }
                        Err(m) => {
                            motivos.insert(hwnd.0 as isize, m);
                            (None, None)
                        }
                    }
                };
                saida.push(Visto { hwnd: hwnd.0 as isize, titulo, minimizada, retrato, hp });
            }
        }
        (saida, quadros, motivos)
    }

    pub fn existe(hwnd: isize) -> bool {
        unsafe { IsWindow(HWND(hwnd as *mut _)).as_bool() }
    }

    /// Copia o bitmap para BGRA de cima para baixo; `None` se o Windows não entregou.
    unsafe fn ler_bitmap(mem: HDC, bmp: HBITMAP, w: u32, h: u32) -> Option<Vec<u8>> {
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
        let linhas = GetDIBits(mem, bmp, 0, h, Some(bgra.as_mut_ptr() as *mut _), &mut info_bmp, DIB_RGB_COLORS);
        (linhas != 0).then_some(bgra)
    }

    /// Desenha a janela num bitmap (funciona atrás de outras janelas). `None` se falhou ou veio
    /// toda preta, o que acontece com o MU em tela cheia.
    unsafe fn por_printwindow(hwnd: HWND, w: u32, h: u32) -> Option<Vec<u8>> {
        let janela_dc = GetDC(hwnd);
        let mem = CreateCompatibleDC(janela_dc);
        let bmp = CreateCompatibleBitmap(janela_dc, w as i32, h as i32);
        let antigo = SelectObject(mem, bmp);
        let ok = PrintWindow(hwnd, mem, PRINT_WINDOW_FLAGS(PW_RENDERFULLCONTENT | 1)).as_bool();
        SelectObject(mem, antigo);
        let bgra = if ok { ler_bitmap(mem, bmp, w, h) } else { None };
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(mem);
        ReleaseDC(hwnd, janela_dc);
        bgra.filter(|b| b.chunks_exact(4).any(|p| p[0] > 8 || p[1] > 8 || p[2] > 8))
    }

    /// Reserva para o MU em tela cheia: copia o que está na tela, na área da janela. Só vale com a
    /// janela visível por cima (o centro dela é dela); coberta, a cópia pegaria outra janela.
    unsafe fn pela_tela(hwnd: HWND, w: u32, h: u32) -> Result<Vec<u8>, &'static str> {
        let mut p = POINT { x: 0, y: 0 };
        if !ClientToScreen(hwnd, &mut p).as_bool() {
            return Err("o Windows não deixou tirar o print");
        }
        let centro = POINT { x: p.x + w as i32 / 2, y: p.y + h as i32 / 2 };
        if GetAncestor(WindowFromPoint(centro), GA_ROOT) != hwnd {
            return Err("o Windows não deixou tirar o print com a janela coberta (tela cheia?)");
        }
        let tela = GetDC(HWND::default());
        let mem = CreateCompatibleDC(tela);
        let bmp = CreateCompatibleBitmap(tela, w as i32, h as i32);
        let antigo = SelectObject(mem, bmp);
        let ok = BitBlt(mem, 0, 0, w as i32, h as i32, tela, p.x, p.y, SRCCOPY).is_ok();
        SelectObject(mem, antigo);
        let bgra = if ok { ler_bitmap(mem, bmp, w, h) } else { None };
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(mem);
        ReleaseDC(HWND::default(), tela);
        bgra.ok_or("o Windows não deixou tirar o print")
    }

    /// Reduz a imagem da janela para o retrato cinza da vigia e, com o HP calibrado para esse
    /// tamanho, lê o HP. Devolve também a imagem inteira, para os prints dos alertas.
    unsafe fn retratar(hwnd: HWND, num: Option<&NumeroHp>, cal: &[Calibracao]) -> Result<(Vec<u8>, Option<u32>, Quadro), &'static str> {
        let mut r = RECT::default();
        GetClientRect(hwnd, &mut r).map_err(|_| "o Windows não informou o tamanho da janela")?;
        let (w, h) = ((r.right - r.left).max(0) as u32, (r.bottom - r.top).max(0) as u32);
        if w == 0 || h == 0 {
            return Err("janela sem área de jogo");
        }
        let bgra = match por_printwindow(hwnd, w, h) {
            Some(b) => b,
            None => pela_tela(hwnd, w, h)?,
        };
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
        Ok((retrato(&q.bgra, w, h), hp, q))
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
