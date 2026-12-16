#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod alertas;
mod comandos;
mod nuvem;
mod prints;
mod servico;
mod win;

fn main() {
    // Coordenadas em pixels reais, para o print bater com a tela em monitores com escala.
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    let cfg = mu_macro_core::perfil::carregar(&servico::caminho_config());
    let s = servico::Servico { cfg: std::sync::Arc::new(std::sync::Mutex::new(cfg)), ..Default::default() };
    let alertas = alertas::Alertas::novo();
    let cfg_alertas = s.cfg.clone();
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(s.clone())
        .manage(alertas.clone())
        .setup(move |app| {
            servico::iniciar(app.handle().clone(), s);
            alertas::iniciar(app.handle().clone(), cfg_alertas, alertas);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            comandos::ler_config,
            comandos::gravar_config,
            comandos::print_do_mu,
            comandos::aprender_numero,
            comandos::estado,
            comandos::estado_alertas,
            comandos::ligar_telegram,
            comandos::mandar_teste,
            comandos::abrir_pasta_prints
        ])
        .run(tauri::generate_context!())
        .expect("erro ao abrir o MU Macro");
}
