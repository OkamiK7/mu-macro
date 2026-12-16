//! Comandos que a interface chama.
use crate::servico::{caminho_config, EstadoUi, Servico};
use crate::win::captura;
use base64::Engine;
use mu_macro_core::perfil::{salvar, validar, Config};
use serde::Serialize;
use tauri::State;

#[derive(Debug, Serialize)]
pub struct PrintMu {
    pub png_base64: String,
    pub largura: u32,
    pub altura: u32,
}

#[tauri::command]
pub fn ler_config(s: State<Servico>) -> Config {
    s.cfg.lock().map(|c| c.clone()).unwrap_or_default()
}

#[tauri::command]
pub fn gravar_config(s: State<Servico>, cfg: Config) -> Result<(), String> {
    validar(&cfg)?;
    salvar(&caminho_config(), &cfg)?;
    *s.cfg.lock().map_err(|_| "erro interno".to_string())? = cfg;
    Ok(())
}

/// O último print do MU, tirado da última vez que ele esteve na frente.
#[tauri::command]
pub fn print_do_mu(s: State<Servico>) -> Result<PrintMu, String> {
    let q = s.ultimo_quadro.lock().map_err(|_| "erro interno".to_string())?.clone();
    let q = q.ok_or("Deixe o MU na frente por um instante e tente de novo.")?;
    Ok(PrintMu {
        png_base64: base64::engine::general_purpose::STANDARD.encode(captura::png(&q)),
        largura: q.w,
        altura: q.h,
    })
}

#[tauri::command]
pub fn estado(s: State<Servico>) -> EstadoUi {
    s.ui.lock().map(|u| u.clone()).unwrap_or_default()
}
