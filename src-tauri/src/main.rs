#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod comandos;
mod nuvem;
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
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(s.clone())
        .setup(move |app| {
            servico::iniciar(app.handle().clone(), s);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            comandos::ler_config,
            comandos::gravar_config,
            comandos::print_do_mu,
            comandos::estado
        ])
        .run(tauri::generate_context!())
        .expect("erro ao abrir o MU Macro");
}
