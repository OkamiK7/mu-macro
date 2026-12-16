#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod win;

fn main() {
    // Coordenadas em pixels reais, para o print bater com a tela em monitores com escala.
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }

    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("erro ao abrir o MU Macro");
}
