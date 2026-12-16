//! Prints dos alertas guardados no PC e relatório das mortes, como fazia o MU Alerta antigo.
//! Ficam em Documentos\MU Macro: prints\<tipo>\<data>_<hora>_<janela>.png e relatorio_mortes.csv.
use crate::win::captura::{png, Quadro};
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn pasta() -> PathBuf {
    dirs::document_dir().unwrap_or_else(std::env::temp_dir).join("MU Macro")
}

/// Data e hora local já formatadas.
#[derive(Debug, Clone, PartialEq)]
pub struct Hora {
    pub data: String,
    pub hora: String,
    /// Para o nome do arquivo: aaaa-mm-dd_hh-mm-ss.
    pub arquivo: String,
}

pub fn hora_de(ano: u16, mes: u16, dia: u16, h: u16, min: u16, s: u16) -> Hora {
    Hora {
        data: format!("{dia:02}/{mes:02}/{ano:04}"),
        hora: format!("{h:02}:{min:02}:{s:02}"),
        arquivo: format!("{ano:04}-{mes:02}-{dia:02}_{h:02}-{min:02}-{s:02}"),
    }
}

#[cfg(windows)]
pub fn agora() -> Hora {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    hora_de(t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)
}

#[cfg(not(windows))]
pub fn agora() -> Hora {
    hora_de(1970, 1, 1, 0, 0, 0)
}

/// Som curto do Windows na hora da morte.
pub fn som_morte() {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::System::Diagnostics::Debug::MessageBeep;
        use windows::Win32::UI::WindowsAndMessaging::MB_ICONEXCLAMATION;
        let _ = MessageBeep(MB_ICONEXCLAMATION);
    }
}

/// Nome da janela que serve como nome de arquivo: só letras, números, - e _.
pub fn limpar_nome(nome: &str) -> String {
    let mut s = String::new();
    for c in nome.chars() {
        if c.is_alphanumeric() || c == '-' || c == '_' {
            s.push(c);
        } else if !s.ends_with('_') {
            s.push('_');
        }
    }
    let s: String = s.trim_matches('_').chars().take(60).collect();
    if s.is_empty() {
        "janela".into()
    } else {
        s
    }
}

/// Grava o PNG em `base\prints\<tipo>\` e devolve o caminho.
pub fn salvar(base: &Path, tipo: &str, janela: &str, hora: &Hora, q: &Quadro) -> std::io::Result<PathBuf> {
    let dir = base.join("prints").join(tipo);
    std::fs::create_dir_all(&dir)?;
    let arq = dir.join(format!("{}_{}.png", hora.arquivo, limpar_nome(janela)));
    std::fs::write(&arq, png(q))?;
    Ok(arq)
}

/// Uma linha em `base\relatorio_mortes.csv` (abre no Excel: ponto e vírgula e UTF-8 com BOM).
/// `extra`: personagem, causa (player, mob ou spot), matador e mapa. As colunas novas vão no fim,
/// então um relatório antigo continua sendo completado sem perder nada.
pub fn anotar_morte(base: &Path, hora: &Hora, janela: &str, print: &Path, extra: &[&str; 4]) -> std::io::Result<()> {
    std::fs::create_dir_all(base)?;
    let arq = base.join("relatorio_mortes.csv");
    let novo = !arq.exists();
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(arq)?;
    if novo {
        f.write_all("\u{feff}data;hora;janela;print;personagem;causa;matador;mapa\r\n".as_bytes())?;
    }
    let caminho = print.to_string_lossy();
    let campos = [hora.data.as_str(), hora.hora.as_str(), janela, caminho.as_ref(), extra[0], extra[1], extra[2], extra[3]].map(|c| c.replace(';', ","));
    f.write_all(format!("{}\r\n", campos.join(";")).as_bytes())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nome_de_arquivo_sem_simbolos() {
        assert_eq!(limpar_nome("MU LAST PvP - [Valhalla - PvP 01] [KamiK] 1"), "MU_LAST_PvP_-_Valhalla_-_PvP_01_KamiK_1");
        assert_eq!(limpar_nome("[]"), "janela");
    }

    #[test]
    fn hora_formatada() {
        let h = hora_de(2026, 12, 6, 9, 5, 7);
        assert_eq!((h.data.as_str(), h.hora.as_str(), h.arquivo.as_str()), ("06/12/2026", "09:05:07", "2026-12-06_09-05-07"));
    }

    #[test]
    fn salva_print_e_relatorio() {
        let base = std::env::temp_dir().join(format!("mu_macro_prints_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let q = Quadro { w: 2, h: 2, bgra: vec![255; 16] };
        let h = hora_de(2026, 12, 16, 10, 0, 0);
        let arq = salvar(&base, "mortes", "MU 1", &h, &q).unwrap();
        assert!(arq.ends_with("prints/mortes/2026-12-16_10-00-00_MU_1.png"));
        assert_eq!(&std::fs::read(&arq).unwrap()[..4], &[0x89, b'P', b'N', b'G']);
        anotar_morte(&base, &h, "MU; 1", &arq, &["KamiK", "player", "XiTeR", "Kanturu"]).unwrap();
        anotar_morte(&base, &h, "MU 2", &arq, &["DLordK", "spot", "mobs do spot", ""]).unwrap();
        let csv = std::fs::read_to_string(base.join("relatorio_mortes.csv")).unwrap();
        let linhas: Vec<&str> = csv.lines().collect();
        assert_eq!(linhas.len(), 3);
        assert_eq!(linhas[0], "\u{feff}data;hora;janela;print;personagem;causa;matador;mapa");
        assert!(linhas[1].starts_with("16/12/2026;10:00:00;MU, 1;"));
        assert!(linhas[1].ends_with(";KamiK;player;XiTeR;Kanturu"));
        assert!(linhas[2].ends_with(";DLordK;spot;mobs do spot;"));
        let _ = std::fs::remove_dir_all(&base);
    }
}
