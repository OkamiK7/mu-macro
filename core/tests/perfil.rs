use mu_macro_core::perfil::*;
use std::fs;

#[test]
fn padrao_tem_um_perfil_e_f12() {
    let c = Config::default();
    assert_eq!(c.perfis.len(), 1);
    assert_eq!(c.perfil().atalhos.parar_tudo, "F12");
    let ordem: Vec<Recurso> = c.perfil().pocoes.regras.iter().map(|r| r.recurso).collect();
    assert_eq!(ordem, vec![Recurso::Hp, Recurso::Sd, Recurso::Mana]);
    assert_eq!(c.max_teclas_por_seg, 20);
    assert!(c.perfil().pocoes.regras.iter().all(|r| r.tecla.is_empty() && !r.ligado));
}

#[test]
fn ida_e_volta_json() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("sub").join("config.json");
    let mut c = Config::default();
    c.perfis[0].nome = "Bk PvP".into();
    c.perfis[0].combo.passos.push(Passo::Tecla { tecla: "1".into(), espera_ms: 100 });
    salvar(&p, &c).unwrap();
    assert_eq!(carregar(&p), c);
}

#[test]
fn arquivo_inexistente_da_padrao() {
    let d = tempfile::tempdir().unwrap();
    assert_eq!(carregar(&d.path().join("nao.json")), Config::default());
}

#[test]
fn arquivo_quebrado_vira_backup() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("config.json");
    fs::write(&p, "{ isso nao e json").unwrap();
    assert_eq!(carregar(&p), Config::default());
    let bak = d.path().join("config.json.quebrado");
    assert_eq!(fs::read_to_string(bak).unwrap(), "{ isso nao e json");
}

#[test]
fn campo_faltando_usa_padrao() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("config.json");
    fs::write(&p, r#"{"versao":1}"#).unwrap();
    let c = carregar(&p);
    assert_eq!(c.perfis.len(), 1);
    assert_eq!(c.perfil().atalhos.parar_tudo, "F12");
}

#[test]
fn gatilho_repetido_recusa() {
    let mut c = Config::default();
    c.perfis[0].combo.gatilho = "X1".into();
    c.perfis[0].pocoes.gatilho = "X1".into();
    let e = validar(&c).unwrap_err();
    assert!(e.contains("repetido"), "{e}");

    let mut c = Config::default();
    c.perfis[0].atalhos.parar_tudo = "X2".into();
    assert!(validar(&c).is_err());
    assert!(validar(&Config::default()).is_ok());
}

#[test]
fn perfil_ativo_fora_da_lista_recusa() {
    let mut c = Config::default();
    c.perfil_ativo = 5;
    assert!(validar(&c).is_err());
}

#[test]
fn calibracao_por_resolucao() {
    let mut c = Config::default();
    c.calibracoes.push(Calibracao { largura: 1280, altura: 720, barras: vec![] });
    c.calibracoes.push(Calibracao { largura: 1920, altura: 1080, barras: vec![] });
    assert_eq!(c.calibracao_para(1920, 1080).unwrap().largura, 1920);
    assert!(c.calibracao_para(800, 600).is_none());
}

#[test]
fn tecla_de_pocao_invalida_recusa() {
    let mut c = Config::default();
    c.perfis[0].pocoes.regras[0].tecla = "F25".into();
    let e = validar(&c).unwrap_err();
    assert!(e.contains("F25"), "{e}");
}

#[test]
fn tecla_de_combo_invalida_recusa() {
    let mut c = Config::default();
    c.perfis[0].combo.passos = vec![Passo::Tecla { tecla: "Numpad3".into(), espera_ms: 100 }];
    assert!(validar(&c).unwrap_err().contains("Numpad3"));
}

#[test]
fn tecla_vazia_pode_salvar() {
    let mut c = Config::default();
    c.perfis[0].combo.passos = vec![Passo::Tecla { tecla: "".into(), espera_ms: 100 }];
    assert!(validar(&c).is_ok());
}

#[test]
fn botao_do_mouse_com_ctrl_conta_como_repetido() {
    let mut c = Config::default();
    c.perfis[0].combo.gatilho = "Ctrl+X1".into();
    c.perfis[0].pocoes.gatilho = "X1".into();
    assert!(validar(&c).unwrap_err().contains("repetido"));
}

#[test]
fn arquivo_que_nao_e_utf8_vira_backup() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("config.json");
    let bytes = b"{\"perfis\":[{\"nome\":\"Padr\xe3o\"}]}".to_vec();
    fs::write(&p, &bytes).unwrap();
    let c = carregar(&p);
    assert_eq!(c.perfis.len(), 1);
    assert_eq!(fs::read(d.path().join("config.json.quebrado")).unwrap(), bytes);
}

#[test]
fn arquivo_com_bom_abre() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("config.json");
    fs::write(&p, "\u{feff}{\"max_teclas_por_seg\": 7}").unwrap();
    assert_eq!(carregar(&p).max_teclas_por_seg, 7);
}

#[test]
fn minutos_parada_fora_da_faixa_recusa() {
    let mut c = mu_macro_core::perfil::Config::default();
    c.alertas.minutos_parada = 0;
    assert_eq!(mu_macro_core::perfil::validar(&c).unwrap_err(), "Tela parada: use de 1 a 30 minutos.");
    c.alertas.minutos_parada = 31;
    assert!(mu_macro_core::perfil::validar(&c).is_err());
    c.alertas.minutos_parada = 30;
    assert!(mu_macro_core::perfil::validar(&c).is_ok());
}

#[test]
fn config_antiga_sem_alertas_abre() {
    let c: mu_macro_core::perfil::Config = serde_json::from_str(r#"{"versao":1,"perfil_ativo":0}"#).unwrap();
    assert!(!c.alertas.ligado);
    assert_eq!(c.alertas.minutos_parada, 3);
    assert_eq!(c.alertas.nome_pc, "");
}
