//! Janela da frente: qual é, se é o MU e se está como administrador.
use mu_macro_core::perfil::FiltroJanela;
use serde::Serialize;

#[derive(Debug, Clone, Default, Serialize)]
pub struct InfoJanela {
    pub hwnd: isize,
    pub pid: u32,
    pub exe: String,
    pub titulo: String,
    /// (x, y, largura, altura) da área cliente, em pixels físicos da tela.
    pub cliente: (i32, i32, u32, u32),
}

/// É o MU, na janela da frente? Mesma regra estrita da vigia: com a regra antiga ("título
/// contém MU") o próprio "MU Macro" contava como MU, o print da calibração saía dele e o
/// combo podia apertar teclas fora do jogo.
pub fn eh_mu(info: &InfoJanela, f: &FiltroJanela) -> bool {
    eh_mu_vigia(info, f)
}

/// Regra mais estrita para a vigia, que olha todas as janelas e não só a da frente.
/// Se o filtro tem exe e o Windows informou o exe da janela, só o exe decide: assim
/// "Mu_Rage — Mozilla Firefox" (firefox.exe) não entra. O título só vale quando o exe
/// é desconhecido ou o filtro não tem exe; aí ele precisa ser igual ao filtro ou começar
/// com ele seguido de algo que não seja letra ("MU", "MU Online", "MU - Servidor"), para
/// não pegar "Mundo", "Music" ou "MU Macro" por acaso.
pub fn eh_mu_vigia(info: &InfoJanela, f: &FiltroJanela) -> bool {
    let titulo = info.titulo.trim().to_lowercase();
    if titulo.starts_with("mu macro") {
        return false;
    }
    let exe = f.exe_contem.trim().to_lowercase();
    if !exe.is_empty() && !info.exe.trim().is_empty() {
        return info.exe.to_lowercase().contains(&exe);
    }
    let filtro = f.titulo_contem.trim().to_lowercase();
    if filtro.is_empty() {
        return false;
    }
    match titulo.strip_prefix(&filtro) {
        Some(resto) => resto.chars().next().map_or(true, |c| !c.is_alphabetic()),
        None => false,
    }
}

#[cfg(windows)]
pub use sistema::*;

#[cfg(not(windows))]
pub fn da_frente() -> Option<InfoJanela> {
    None
}
#[cfg(not(windows))]
pub fn processo_eh_admin(_pid: u32) -> Option<bool> {
    None
}
#[cfg(not(windows))]
pub fn eu_sou_admin() -> bool {
    false
}

#[cfg(windows)]
mod sistema {
    use super::InfoJanela;
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, HANDLE, POINT, RECT};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
    use windows::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, QueryFullProcessImageNameW,
        PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClientRect, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
    };

    pub fn da_frente() -> Option<InfoJanela> {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.0.is_null() || IsIconic(hwnd).as_bool() {
                return None;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            let mut buf = [0u16; 512];
            let n = GetWindowTextW(hwnd, &mut buf);
            let titulo = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
            let exe = nome_exe(pid).unwrap_or_default();
            // Os dois cantos passam por ClientToScreen: assim origem e tamanho ficam em pixels
            // reais mesmo quando o MU não entende escala do Windows (125%, 150%).
            let mut r = RECT::default();
            GetClientRect(hwnd, &mut r).ok()?;
            let mut p = POINT { x: r.left, y: r.top };
            let mut q = POINT { x: r.right, y: r.bottom };
            let _ = ClientToScreen(hwnd, &mut p);
            let _ = ClientToScreen(hwnd, &mut q);
            let w = (q.x - p.x).max(0) as u32;
            let h = (q.y - p.y).max(0) as u32;
            Some(InfoJanela { hwnd: hwnd.0 as isize, pid, exe, titulo, cliente: (p.x, p.y, w, h) })
        }
    }

    pub(crate) fn nome_exe(pid: u32) -> Option<String> {
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut buf = [0u16; 1024];
            let mut n = buf.len() as u32;
            let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n);
            let _ = CloseHandle(h);
            r.ok()?;
            Some(String::from_utf16_lossy(&buf[..n as usize]))
        }
    }

    fn elevado(processo: HANDLE) -> Option<bool> {
        unsafe {
            let mut token = HANDLE::default();
            if OpenProcessToken(processo, TOKEN_QUERY, &mut token).is_err() {
                // Sem acesso ao token de outro processo: quase sempre é porque ele está elevado.
                return Some(true);
            }
            let mut el = TOKEN_ELEVATION::default();
            let mut tam = 0u32;
            let r = GetTokenInformation(
                token,
                TokenElevation,
                Some(&mut el as *mut _ as *mut _),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut tam,
            );
            let _ = CloseHandle(token);
            r.ok()?;
            Some(el.TokenIsElevated != 0)
        }
    }

    /// O processo (o MU) roda como administrador?
    pub fn processo_eh_admin(pid: u32) -> Option<bool> {
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let r = elevado(h);
            let _ = CloseHandle(h);
            r
        }
    }

    pub fn eu_sou_admin() -> bool {
        unsafe { elevado(GetCurrentProcess()) == Some(true) }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn info(exe: &str, titulo: &str) -> InfoJanela {
        InfoJanela { exe: exe.into(), titulo: titulo.into(), ..Default::default() }
    }

    #[test]
    fn casa_pelo_exe_sem_maiusculas() {
        let f = FiltroJanela { exe_contem: "main.exe".into(), titulo_contem: "".into() };
        assert!(eh_mu(&info("C:\\MU\\MAIN.EXE", "qualquer"), &f));
    }

    #[test]
    fn casa_pelo_titulo() {
        let f = FiltroJanela { exe_contem: "".into(), titulo_contem: "MU".into() };
        assert!(eh_mu(&info("x.exe", "MU Online"), &f));
        assert!(!eh_mu(&info("x.exe", "Bloco de notas"), &f));
    }

    #[test]
    fn vigia_nao_pega_outros_programas() {
        let f = FiltroJanela { exe_contem: "main.exe".into(), titulo_contem: "MU".into() };
        assert!(eh_mu_vigia(&info("C:\\MU\\main.exe", "Qualquer"), &f));
        assert!(eh_mu_vigia(&info("C:\\MU\\Main.exe", "MU LAST PvP - [Valhalla - PvP 01]"), &f));
        // exe desconhecido: o título decide
        assert!(eh_mu_vigia(&info("", "MU"), &f));
        assert!(eh_mu_vigia(&info("", "mu online"), &f));
        assert!(eh_mu_vigia(&info("", "MU - Last MU"), &f));
        assert!(!eh_mu_vigia(&info("", "Mundo"), &f));
        // exe conhecido e diferente: não entra, mesmo com título parecido
        assert!(!eh_mu_vigia(&info("C:\\Program Files\\Mozilla Firefox\\firefox.exe", "Mu_Rage — Mozilla Firefox"), &f));
        assert!(!eh_mu_vigia(&info("firefox.exe", "MU - Last MU — Mozilla Firefox"), &f));
        assert!(!eh_mu_vigia(&info("x.exe", "MU"), &f));
        assert!(!eh_mu_vigia(&info("mu-macro.exe", "MU Macro"), &f));
        assert!(!eh_mu_vigia(&info("chrome.exe", "YouTube Music"), &f));
        assert!(!eh_mu_vigia(&info("discord.exe", "#mu-online - Discord"), &f));
    }

    #[test]
    fn vigia_sem_exe_no_filtro_usa_o_titulo() {
        let f = FiltroJanela { exe_contem: "".into(), titulo_contem: "MU".into() };
        assert!(eh_mu_vigia(&info("x.exe", "MU Online"), &f));
        assert!(!eh_mu_vigia(&info("x.exe", "Mundo"), &f));
    }

    #[test]
    fn frente_nao_confunde_o_proprio_programa_nem_navegador() {
        let f = FiltroJanela { exe_contem: "main.exe".into(), titulo_contem: "MU".into() };
        assert!(eh_mu(&info("C:\\mulastpvp\\main.exe", "MU LAST PvP - [Valhalla - PvP 01]"), &f));
        assert!(!eh_mu(&info("C:\\Users\\x\\AppData\\Local\\MU Macro\\mu-macro.exe", "MU Macro"), &f));
        assert!(!eh_mu(&info("firefox.exe", "Muse — Mozilla Firefox"), &f));
        assert!(!eh_mu(&info("chrome.exe", "YouTube Music"), &f));
    }

    #[test]
    fn filtro_vazio_nao_casa() {
        let f = FiltroJanela { exe_contem: " ".into(), titulo_contem: "".into() };
        assert!(!eh_mu(&info("main.exe", "MU"), &f));
    }
}
