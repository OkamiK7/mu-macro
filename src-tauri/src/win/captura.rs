//! Print da área cliente do MU (que está na frente) e amostragem de cores.
use super::janela::InfoJanela;
use mu_macro_core::leitura::Rgb;

/// Imagem BGRA, linha 0 em cima.
#[derive(Debug, Clone)]
pub struct Quadro {
    pub w: u32,
    pub h: u32,
    pub bgra: Vec<u8>,
}

/// Cor média de um quadrado 3x3 em volta de cada ponto.
pub fn amostrar(q: &Quadro, pts: &[(u32, u32)]) -> Vec<Rgb> {
    pts.iter()
        .map(|&(x, y)| {
            let (mut r, mut g, mut b, mut n) = (0u32, 0u32, 0u32, 0u32);
            for yy in y.saturating_sub(1)..=(y + 1).min(q.h.saturating_sub(1)) {
                for xx in x.saturating_sub(1)..=(x + 1).min(q.w.saturating_sub(1)) {
                    let i = ((yy * q.w + xx) * 4) as usize;
                    if i + 2 < q.bgra.len() {
                        b += q.bgra[i] as u32;
                        g += q.bgra[i + 1] as u32;
                        r += q.bgra[i + 2] as u32;
                        n += 1;
                    }
                }
            }
            if n == 0 {
                (0, 0, 0)
            } else {
                ((r / n) as u8, (g / n) as u8, (b / n) as u8)
            }
        })
        .collect()
}

/// PNG (RGB) do quadro, para a tela de calibração.
pub fn png(q: &Quadro) -> Vec<u8> {
    let mut rgb = Vec::with_capacity((q.w * q.h * 3) as usize);
    for px in q.bgra.chunks_exact(4) {
        rgb.extend_from_slice(&[px[2], px[1], px[0]]);
    }
    let mut saida = vec![];
    {
        let mut enc = png::Encoder::new(&mut saida, q.w, q.h);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        if let Ok(mut w) = enc.write_header() {
            let _ = w.write_image_data(&rgb);
        }
    }
    saida
}

/// JPEG do quadro para o Telegram: uns 300 KB contra 3 MB do PNG (o Telegram recomprime a foto de qualquer jeito).
pub fn jpg(q: &Quadro) -> Vec<u8> {
    let mut saida = vec![];
    let enc = jpeg_encoder::Encoder::new(&mut saida, 85);
    if enc.encode(&q.bgra, q.w as u16, q.h as u16, jpeg_encoder::ColorType::Bgra).is_err() {
        return vec![];
    }
    saida
}

#[cfg(not(windows))]
pub fn capturar(_info: &InfoJanela, _ret: (u32, u32, u32, u32)) -> Option<Quadro> {
    None
}

/// Copia da tela um retângulo `ret` (x, y, largura, altura) da área cliente do MU.
/// O MU está na frente, então o que está na tela é ele.
#[cfg(windows)]
pub fn capturar(info: &InfoJanela, ret: (u32, u32, u32, u32)) -> Option<Quadro> {
    use windows::Win32::Graphics::Gdi::*;
    let (cx, cy, cw, ch) = info.cliente;
    let (rx, ry) = (ret.0.min(cw), ret.1.min(ch));
    let (w, h) = (ret.2.min(cw - rx), ret.3.min(ch - ry));
    if w == 0 || h == 0 {
        return None;
    }
    let (x, y) = (cx + rx as i32, cy + ry as i32);
    unsafe {
        let tela = GetDC(None);
        let mem = CreateCompatibleDC(tela);
        let bmp = CreateCompatibleBitmap(tela, w as i32, h as i32);
        let antigo = SelectObject(mem, bmp);
        let ok = BitBlt(mem, 0, 0, w as i32, h as i32, tela, x, y, SRCCOPY).is_ok();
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
        SelectObject(mem, antigo);
        let linhas = if ok {
            GetDIBits(mem, bmp, 0, h, Some(bgra.as_mut_ptr() as *mut _), &mut info_bmp, DIB_RGB_COLORS)
        } else {
            0
        };
        let _ = DeleteObject(bmp);
        let _ = DeleteDC(mem);
        ReleaseDC(None, tela);
        if linhas == 0 {
            return None;
        }
        Some(Quadro { w, h, bgra })
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn amostra_cor_media() {
        let mut bgra = vec![0u8; 4 * 4 * 4];
        for px in bgra.chunks_exact_mut(4) {
            px.copy_from_slice(&[20, 20, 200, 255]);
        }
        let q = Quadro { w: 4, h: 4, bgra };
        assert_eq!(amostrar(&q, &[(0, 0), (3, 3)]), vec![(200, 20, 20), (200, 20, 20)]);
    }

    #[test]
    fn png_tem_assinatura() {
        let q = Quadro { w: 2, h: 2, bgra: vec![255; 16] };
        assert_eq!(&png(&q)[..4], &[0x89, b'P', b'N', b'G']);
    }
}
