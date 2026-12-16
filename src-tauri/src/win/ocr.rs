//! Leitor de texto (OCR) que já vem no Windows 10/11, o mesmo que o MU Alerta antigo usava.
//! Lê a faixa da frase "X KILLED Y" no meio de baixo da janela do MU.
use super::captura::Quadro;

/// Recorta a faixa (fração x0, y0, x1, y1), aumenta 2x (4x no cinza) e deixa só o texto claro ou
/// colorido do jogo em preto sobre branco (como `mascara_texto_claro` do MU Alerta).
/// `cinza`: tons de cinza invertidos e ampliados 4x, sem limiar; erra mais o resto da frase, mas
/// acerta letras finas do nome ("FELPS") que a máscara 2x lê errado ("FEI-PS").
pub fn preparar(q: &Quadro, r: (f32, f32, f32, f32), cinza: bool) -> Quadro {
    let escala: u32 = if cinza { 4 } else { 2 };
    let px = |f: f32, lim: u32| ((f * lim as f32).round() as u32).min(lim);
    let (x0, y0, x1, y1) = (px(r.0, q.w), px(r.1, q.h), px(r.2, q.w), px(r.3, q.h));
    let (w, h) = (x1.saturating_sub(x0) * escala, y1.saturating_sub(y0) * escala);
    let mut bgra = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let i = (((y0 + y / escala) * q.w + x0 + x / escala) * 4) as usize;
            let maior = q.bgra[i].max(q.bgra[i + 1]).max(q.bgra[i + 2]);
            let v = if cinza { 255 - maior } else if maior >= 150 { 0 } else { 255 };
            bgra.extend_from_slice(&[v, v, v, 255]);
        }
    }
    Quadro { w, h, bgra }
}

#[cfg(windows)]
mod imp {
    use super::Quadro;
    use windows::core::{Result, HSTRING};
    use windows::Globalization::Language;
    use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::DataWriter;
    use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};

    thread_local! {
        static MOTOR: Option<OcrEngine> = unsafe {
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
            Language::CreateLanguage(&HSTRING::from("en-US"))
                .and_then(|l| OcrEngine::TryCreateFromLanguage(&l))
                .or_else(|_| OcrEngine::TryCreateFromUserProfileLanguages())
                .ok()
        };
    }

    fn ler_com(m: &OcrEngine, q: &Quadro) -> Result<Vec<String>> {
        let dw = DataWriter::new()?;
        dw.WriteBytes(&q.bgra)?;
        let bmp = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
            &dw.DetachBuffer()?,
            BitmapPixelFormat::Bgra8,
            q.w as i32,
            q.h as i32,
            BitmapAlphaMode::Premultiplied,
        )?;
        let r = m.RecognizeAsync(&bmp)?.get()?;
        r.Lines()?.into_iter().map(|l| Ok(l.Text()?.to_string())).collect()
    }

    /// Linhas de texto da imagem. Vazio se o Windows não tiver o OCR ou a leitura falhar.
    pub fn ler(q: &Quadro) -> Vec<String> {
        if q.w == 0 || q.h == 0 {
            return vec![];
        }
        MOTOR.with(|m| m.as_ref().and_then(|m| ler_com(m, q).ok()).unwrap_or_default())
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Quadro;
    pub fn ler(_q: &Quadro) -> Vec<String> {
        vec![]
    }
}

/// Linhas lidas na faixa da frase de morte da janela.
pub fn ler_frase(q: &Quadro) -> Vec<String> {
    imp::ler(&preparar(q, mu_macro_core::matador::REGIAO_FRASE, false))
}

/// Frases "X KILLED Y" da janela. Se o nome de quem matou vier com caractere impossível, lê de
/// novo com o outro tratamento da imagem para corrigir.
pub fn ler_kills(q: &Quadro) -> Vec<mu_macro_core::matador::Kill> {
    use mu_macro_core::matador::{achar_kills, corrigir_matador, nome_valido};
    let mut kills = achar_kills(&ler_frase(q));
    if kills.iter().any(|k| !nome_valido(&k.matador)) {
        corrigir_matador(&mut kills, &imp::ler(&preparar(q, mu_macro_core::matador::REGIAO_FRASE, true)));
    }
    kills
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mascara_deixa_o_texto_claro_preto_e_dobra_o_tamanho() {
        // 4x2: um pixel claro (texto) no canto de cima à esquerda, o resto escuro
        let mut bgra = vec![20u8; 4 * 2 * 4];
        bgra[0..4].copy_from_slice(&[200, 200, 200, 255]);
        let p = preparar(&Quadro { w: 4, h: 2, bgra }, (0.0, 0.0, 1.0, 1.0), false);
        assert_eq!((p.w, p.h), (8, 4));
        assert_eq!(&p.bgra[0..4], &[0, 0, 0, 255]);
        assert_eq!(&p.bgra[8..12], &[255, 255, 255, 255]);
    }

    /// Lê os prints de uma lista (um caminho de PNG por linha, em MU_PRINTS). Para conferir o OCR
    /// nos prints de morte guardados: `cargo test -- --ignored --nocapture prints_reais`.
    #[test]
    #[ignore]
    fn prints_reais() {
        let lista = std::fs::read_to_string(std::env::var("MU_PRINTS").unwrap()).unwrap();
        for arq in lista.lines().filter(|l| !l.trim().is_empty()) {
            let dec = png::Decoder::new(std::fs::File::open(arq.trim()).unwrap());
            let mut r = dec.read_info().unwrap();
            let mut buf = vec![0; r.output_buffer_size()];
            let info = r.next_frame(&mut buf).unwrap();
            let passo = info.color_type.samples();
            let bgra: Vec<u8> = buf[..info.buffer_size()].chunks(passo).flat_map(|p| [p[2], p[1], p[0], 255]).collect();
            let q = Quadro { w: info.width, h: info.height, bgra };
            let (linhas, kills) = (ler_frase(&q), ler_kills(&q));
            println!("{} | {:?} | {:?}", arq.rsplit('\\').next().unwrap(), linhas, kills);
        }
    }
}
