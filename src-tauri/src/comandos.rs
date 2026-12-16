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

#[tauri::command]
pub fn estado_alertas(a: State<crate::alertas::Alertas>) -> crate::alertas::EstadoAlertas {
    a.estado.lock().map(|e| e.clone()).unwrap_or_default()
}

/// Cadastra o PC se precisar, pede um código e abre o bot do Telegram com ele.
#[tauri::command]
pub async fn ligar_telegram(
    app: tauri::AppHandle,
    s: State<'_, Servico>,
    a: State<'_, crate::alertas::Alertas>,
) -> Result<String, String> {
    use tauri_plugin_opener::OpenerExt;
    let nome = crate::alertas::nome_do_pc(&*s.cfg.lock().map_err(|_| "erro interno".to_string())?);
    let guardada = a.nuvem.clone();
    let mut n = guardada.lock().map_err(|_| "erro interno".to_string())?.clone();
    let link = tauri::async_runtime::spawn_blocking(move || {
        n.garantir_pc(&nome)?;
        if let Ok(mut g) = guardada.lock() {
            *g = n.clone();
        }
        n.codigo()
    })
    .await
    .map_err(|_| "erro interno".to_string())??;
    let _ = app.opener().open_url(&link, None::<&str>);
    Ok(link)
}

/// Manda uma mensagem de teste para o Telegram ligado.
#[tauri::command]
pub async fn mandar_teste(a: State<'_, crate::alertas::Alertas>) -> Result<(), String> {
    use crate::nuvem::Resultado;
    let n = a.nuvem.lock().map_err(|_| "erro interno".to_string())?.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if !n.eu().map(|e| e.telegram_ligado).unwrap_or(false) {
            return Err("Ligue o Telegram primeiro.".to_string());
        }
        match n.evento(&serde_json::json!({ "tipo": "teste" })) {
            Resultado::Ok => Ok(()),
            Resultado::Descartar => Err("O servidor recusou o teste.".to_string()),
            Resultado::TentarDepois => Err("Sem conexão com o servidor de alertas.".to_string()),
        }
    })
    .await
    .map_err(|_| "erro interno".to_string())?
}
