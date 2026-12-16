//! Lê números da interface do MU (o HP embaixo do cristal) comparando cada dígito com os
//! que o usuário ensinou na calibração. O OCR do Windows erra muito nessa fonte pequena;
//! a fonte do jogo é sempre igual, então comparar com dígitos aprendidos é mais confiável.
use serde::{Deserialize, Serialize};

/// Pixel aceso: o canal mais fraco passa deste valor (o texto do MU é branco). Com 120 o
/// meio-tom do fundo deformava os dígitos nas capturas reais; com 170 eles saem limpos.
pub const ACESO: u8 = 170;
/// Desenhos guardados por dígito: o mesmo dígito sai com meio pixel de diferença conforme o
/// número fica centralizado, então cada variação ensinada vira mais um modelo.
pub const VARIACOES: usize = 8;
/// Diferença máxima (fração de pixels diferentes) para aceitar um dígito.
pub const LIMITE_DIF: f32 = 0.2;
/// Pedaços com menos pixels acesos que isso são sujeira, não dígito.
const MIN_PIXELS: usize = 4;

/// Um dígito aprendido: o desenho dele em pixels acesos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Glifo {
    pub digito: char,
    pub w: u32,
    pub h: u32,
    pub bits: Vec<bool>,
}

/// Imagem BGRA, linha 0 em cima.
pub struct Recorte<'a> {
    pub bgra: &'a [u8],
    pub w: u32,
    pub h: u32,
}

/// Recorta a região (x0, y0, x1, y1), em frações de 0 a 1, de uma imagem BGRA.
pub fn recortar(bgra: &[u8], w: u32, h: u32, regiao: (f32, f32, f32, f32)) -> (Vec<u8>, u32, u32) {
    let px = |f: f32, total: u32| ((f.clamp(0.0, 1.0) * total as f32).round() as u32).min(total);
    let (x0, x1) = (px(regiao.0.min(regiao.2), w), px(regiao.0.max(regiao.2), w));
    let (y0, y1) = (px(regiao.1.min(regiao.3), h), px(regiao.1.max(regiao.3), h));
    let (rw, rh) = (x1 - x0, y1 - y0);
    let mut saida = Vec::with_capacity((rw * rh * 4) as usize);
    for y in y0..y1 {
        let i = ((y * w + x0) * 4) as usize;
        let f = i + (rw * 4) as usize;
        saida.extend_from_slice(bgra.get(i..f).unwrap_or(&[]));
    }
    if saida.len() != (rw * rh * 4) as usize {
        return (vec![], 0, 0);
    }
    (saida, rw, rh)
}

fn aceso(r: &Recorte, x: u32, y: u32) -> bool {
    let i = ((y * r.w + x) * 4) as usize;
    r.bgra.get(i..i + 3).map_or(false, |p| p[0].min(p[1]).min(p[2]) >= ACESO)
}

/// Separa os dígitos da esquerda para a direita: (largura, altura, pixels acesos).
/// Usa só a faixa de linhas mais alta com texto, para ignorar sujeira acima ou abaixo.
pub fn separar(r: &Recorte) -> Vec<(u32, u32, Vec<bool>)> {
    let (mut melhor, mut atual) = ((0u32, 0u32), (0u32, 0u32)); // (início, altura)
    for y in 0..r.h {
        if (0..r.w).any(|x| aceso(r, x, y)) {
            if atual.1 == 0 {
                atual.0 = y;
            }
            atual.1 += 1;
            if atual.1 > melhor.1 {
                melhor = atual;
            }
        } else {
            atual.1 = 0;
        }
    }
    if melhor.1 == 0 {
        return vec![];
    }
    let (y0, y1) = (melhor.0, melhor.0 + melhor.1);
    let coluna = |x: u32| (y0..y1).any(|y| aceso(r, x, y));
    let mut glifos = vec![];
    let mut x = 0;
    while x < r.w {
        if !coluna(x) {
            x += 1;
            continue;
        }
        let x0 = x;
        while x < r.w && coluna(x) {
            x += 1;
        }
        let linha = |y: u32| (x0..x).any(|xx| aceso(r, xx, y));
        let gy0 = (y0..y1).find(|&y| linha(y)).unwrap_or(y0);
        let gy1 = (y0..y1).rev().find(|&y| linha(y)).map_or(y1, |y| y + 1);
        let mut bits = Vec::with_capacity(((x - x0) * (gy1 - gy0)) as usize);
        for y in gy0..gy1 {
            for xx in x0..x {
                bits.push(aceso(r, xx, y));
            }
        }
        if bits.iter().filter(|&&b| b).count() >= MIN_PIXELS {
            glifos.push((x - x0, gy1 - gy0, bits));
        }
    }
    glifos
}

/// Fração de pixels diferentes entre um pedaço e um dígito aprendido, ou `None` se o
/// tamanho for bem diferente (mais de 2 pixels).
fn diferenca(w: u32, h: u32, bits: &[bool], t: &Glifo) -> Option<f32> {
    if w.abs_diff(t.w) > 2 || h.abs_diff(t.h) > 2 || t.w == 0 || t.h == 0 {
        return None;
    }
    let mut dif = 0u32;
    for y in 0..t.h {
        for x in 0..t.w {
            let (gx, gy) = (x * w / t.w, y * h / t.h);
            if bits[(gy * w + gx) as usize] != t.bits[(y * t.w + x) as usize] {
                dif += 1;
            }
        }
    }
    Some(dif as f32 / (t.w * t.h) as f32)
}

/// Lê o número. `None` quando algum dígito não bate com nenhum aprendido: melhor não ler
/// do que ler errado e mandar um alerta falso.
pub fn ler(r: &Recorte, modelos: &[Glifo]) -> Option<u32> {
    let glifos = separar(r);
    if glifos.is_empty() || glifos.len() > 9 {
        return None;
    }
    let mut n: u32 = 0;
    for (w, h, bits) in &glifos {
        let (dif, digito) = modelos
            .iter()
            .filter_map(|t| diferenca(*w, *h, bits, t).map(|d| (d, t.digito)))
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        if dif > LIMITE_DIF {
            return None;
        }
        n = n.checked_mul(10)?.checked_add(digito.to_digit(10)?)?;
    }
    Some(n)
}

/// Aprende os dígitos do recorte, sabendo que ele mostra `valor` (ex.: "1545").
pub fn aprender(r: &Recorte, valor: &str, modelos: &mut Vec<Glifo>) -> Result<(), String> {
    let digitos: Vec<char> = valor.chars().filter(|c| !c.is_whitespace()).collect();
    if digitos.is_empty() || !digitos.iter().all(|c| c.is_ascii_digit()) {
        return Err("Digite só o número que aparece no retângulo, por exemplo 1545.".into());
    }
    let glifos = separar(r);
    if glifos.len() != digitos.len() {
        return Err(format!(
            "Achei {} dígito(s) no retângulo, mas o valor tem {}. Marque o retângulo bem justo em volta do número.",
            glifos.len(),
            digitos.len()
        ));
    }
    for ((w, h, bits), digito) in glifos.into_iter().zip(digitos) {
        let novo = Glifo { digito, w, h, bits };
        if modelos.contains(&novo) {
            continue;
        }
        // Passou do limite: sai a variação mais antiga desse dígito.
        if modelos.iter().filter(|t| t.digito == digito).count() >= VARIACOES {
            let i = modelos.iter().position(|t| t.digito == digito).unwrap();
            modelos.remove(i);
        }
        modelos.push(novo);
    }
    modelos.sort_by_key(|t| t.digito);
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Desenha linhas de texto ('#' aceso) numa imagem BGRA.
    fn imagem(linhas: &[&str]) -> (Vec<u8>, u32, u32) {
        let (w, h) = (linhas[0].len() as u32, linhas.len() as u32);
        let mut bgra = vec![0u8; (w * h * 4) as usize];
        for (y, l) in linhas.iter().enumerate() {
            for (x, c) in l.chars().enumerate() {
                let v = if c == '#' { 230 } else { 20 };
                let i = (y * w as usize + x) * 4;
                bgra[i..i + 4].copy_from_slice(&[v, v, v, 255]);
            }
        }
        (bgra, w, h)
    }

    // "10" numa fonte inventada, com sujeira abaixo (deve ser ignorada).
    const DEZ: &[&str] = &[
        "..........",
        ".#...###..",
        "##..#...#.",
        ".#..#...#.",
        ".#..#...#.",
        "###..###..",
        "..........",
        "......#...",
    ];
    const UM_ZERO_ZERO: &[&str] = &[
        ".#...###...###.",
        "##..#...#.#...#",
        ".#..#...#.#...#",
        ".#..#...#.#...#",
        "###..###...###.",
    ];
    const ZERO: &[&str] = &["......", ".###..", "#...#.", "#...#.", "#...#.", ".###..", "......"];

    fn rec(img: &(Vec<u8>, u32, u32)) -> Recorte<'_> {
        Recorte { bgra: &img.0, w: img.1, h: img.2 }
    }

    #[test]
    fn separa_dois_digitos_e_ignora_sujeira() {
        let img = imagem(DEZ);
        let g = separar(&rec(&img));
        assert_eq!(g.len(), 2);
        assert_eq!((g[0].0, g[0].1), (3, 5));
        assert_eq!((g[1].0, g[1].1), (5, 5));
    }

    #[test]
    fn aprende_e_le_outro_numero() {
        let mut modelos = vec![];
        aprender(&rec(&imagem(DEZ)), "10", &mut modelos).unwrap();
        assert_eq!(ler(&rec(&imagem(UM_ZERO_ZERO)), &modelos), Some(100));
        assert_eq!(ler(&rec(&imagem(ZERO)), &modelos), Some(0));
    }

    #[test]
    fn digito_desconhecido_nao_le() {
        let mut modelos = vec![];
        aprender(&rec(&imagem(ZERO)), "0", &mut modelos).unwrap();
        assert_eq!(ler(&rec(&imagem(DEZ)), &modelos), None);
    }

    #[test]
    fn aprender_confere_quantidade_de_digitos() {
        let mut modelos = vec![];
        assert!(aprender(&rec(&imagem(DEZ)), "100", &mut modelos).is_err());
        assert!(aprender(&rec(&imagem(DEZ)), "1a", &mut modelos).is_err());
        assert!(modelos.is_empty());
    }

    #[test]
    fn guarda_variacoes_sem_repetir() {
        let mut modelos = vec![];
        aprender(&rec(&imagem(DEZ)), "10", &mut modelos).unwrap();
        aprender(&rec(&imagem(DEZ)), "10", &mut modelos).unwrap();
        assert_eq!(modelos.len(), 2);
        // o mesmo desenho ensinado como outro dígito vira mais um modelo, não troca o antigo
        aprender(&rec(&imagem(ZERO)), "8", &mut modelos).unwrap();
        assert_eq!(modelos.len(), 3);
        let mut cheio: Vec<Glifo> = (0..VARIACOES as u32).map(|w| Glifo { digito: '0', w: w + 20, h: 5, bits: vec![] }).collect();
        aprender(&rec(&imagem(ZERO)), "0", &mut cheio).unwrap();
        assert_eq!(cheio.len(), VARIACOES);
        assert!(cheio.iter().all(|t| t.w != 20), "sai o mais antigo");
        assert_eq!(ler(&rec(&imagem(ZERO)), &cheio), Some(0));
    }

    #[test]
    fn imagem_vazia_nao_le() {
        let img = imagem(&["....", "...."]);
        assert_eq!(ler(&rec(&img), &[]), None);
    }

    #[test]
    fn recorta_a_regiao_certa() {
        let img = imagem(UM_ZERO_ZERO);
        let (r, w, h) = recortar(&img.0, img.1, img.2, (0.0, 0.0, 5.0 / 15.0, 1.0));
        assert_eq!((w, h), (5, 5));
        let mut modelos = vec![];
        aprender(&rec(&imagem(DEZ)), "10", &mut modelos).unwrap();
        assert_eq!(ler(&Recorte { bgra: &r, w, h }, &modelos), Some(1));
    }
}
