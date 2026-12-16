//! Comandos que a interface chama.
use crate::servico::{caminho_config, EstadoUi, Servico};
use crate::win::captura;
use base64::Engine;
use mu_macro_core::numeros;
use mu_macro_core::perfil::{salvar, validar, Config, NumeroHp};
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
    if let Ok(mut c) = s.quadro_calibracao.lock() {
        *c = Some(q.clone());
    }
    Ok(PrintMu {
        png_base64: base64::engine::general_purpose::STANDARD.encode(captura::png(&q)),
        largura: q.w,
        altura: q.h,
    })
}

#[derive(Debug, Serialize)]
pub struct NumeroAprendido {
    /// O que o programa consegue ler agora no retângulo, com os dígitos que já sabe.
    pub lido: Option<u32>,
    pub numero_hp: NumeroHp,
}

/// Ensina os dígitos do jogo: `regiao` (frações de 0 a 1 no print da aba Calibrar) mostra
/// `valor`. Com `eh_hp`, essa região passa a ser onde a vigia lê o HP.
#[tauri::command]
pub fn aprender_numero(s: State<Servico>, regiao: (f32, f32, f32, f32), valor: String, eh_hp: bool) -> Result<NumeroAprendido, String> {
    let q = s.quadro_calibracao.lock().map_err(|_| "erro interno".to_string())?.clone();
    let q = q.ok_or("Tire o print do MU primeiro.")?;
    let (rec, rw, rh) = numeros::recortar(&q.bgra, q.w, q.h, regiao);
    let r = numeros::Recorte { bgra: &rec, w: rw, h: rh };
    let mut cfg = s.cfg.lock().map_err(|_| "erro interno".to_string())?.clone();
    // Dígitos de outro tamanho de janela não servem: começa de novo.
    let mut n = cfg
        .numero_hp
        .clone()
        .filter(|n| n.largura == q.w && n.altura == q.h)
        .unwrap_or(NumeroHp { largura: q.w, altura: q.h, regiao: None, digitos: vec![] });
    numeros::aprender(&r, &valor, &mut n.digitos)?;
    if eh_hp {
        n.regiao = Some(regiao);
    }
    let lido = numeros::ler(&r, &n.digitos);
    cfg.numero_hp = Some(n.clone());
    validar(&cfg)?;
    salvar(&caminho_config(), &cfg)?;
    *s.cfg.lock().map_err(|_| "erro interno".to_string())? = cfg;
    Ok(NumeroAprendido { lido, numero_hp: n })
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

/// Abre Documentos\MU Macro (prints e relatório das mortes) no Explorer.
#[tauri::command]
pub fn abrir_pasta_prints() -> Result<(), String> {
    let p = crate::prints::pasta();
    std::fs::create_dir_all(&p).map_err(|e| e.to_string())?;
    std::process::Command::new("explorer").arg(&p).spawn().map(|_| ()).map_err(|e| e.to_string())
}
