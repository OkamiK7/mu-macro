use mu_macro_core::combo::*;
use mu_macro_core::perfil::*;

fn combo(passos: Vec<Passo>) -> Combo { Combo { passos, modo: ModoCombo::Segurar, gatilho: "X2".into() } }

#[test]
fn segurar_liga_e_desliga() {
    let mut m = MotorCombo::default();
    m.gatilho(ModoCombo::Segurar, true, 0);
    assert!(m.ativo());
    m.gatilho(ModoCombo::Segurar, false, 10);
    assert!(!m.ativo());
}

#[test]
fn alternar_inverte_e_ignora_subida() {
    let mut m = MotorCombo::default();
    m.gatilho(ModoCombo::Alternar, true, 0);
    m.gatilho(ModoCombo::Alternar, false, 5);
    assert!(m.ativo());
    m.gatilho(ModoCombo::Alternar, true, 10);
    assert!(!m.ativo());
}

#[test]
fn sequencia_com_esperas() {
    let c = combo(vec![
        Passo::Tecla { tecla: "1".into(), espera_ms: 100 },
        Passo::Clique { botao: Botao::Direito, espera_ms: 200 },
    ]);
    let mut m = MotorCombo::default();
    m.gatilho(ModoCombo::Segurar, true, 0);
    assert_eq!(m.tick(&c, 0), Some(Acao::Tecla("1".into())));
    assert_eq!(m.tick(&c, 50), None);
    assert_eq!(m.tick(&c, 100), Some(Acao::Clique(Botao::Direito)));
    assert_eq!(m.tick(&c, 250), None);
    assert_eq!(m.tick(&c, 300), Some(Acao::Tecla("1".into())));
}

#[test]
fn esperar_atrasa() {
    let c = combo(vec![
        Passo::Tecla { tecla: "1".into(), espera_ms: 0 },
        Passo::Esperar { ms: 500 },
    ]);
    let mut m = MotorCombo::default();
    m.gatilho(ModoCombo::Segurar, true, 0);
    assert_eq!(m.tick(&c, 0), Some(Acao::Tecla("1".into())));
    assert_eq!(m.tick(&c, 1), None);
    assert_eq!(m.tick(&c, 400), None);
    assert_eq!(m.tick(&c, 501), Some(Acao::Tecla("1".into())));
}

#[test]
fn desligado_nao_age() {
    let c = combo(vec![Passo::Tecla { tecla: "1".into(), espera_ms: 0 }]);
    let mut m = MotorCombo::default();
    assert_eq!(m.tick(&c, 0), None);
}

#[test]
fn sem_passos_nao_ativa() {
    let c = combo(vec![]);
    let mut m = MotorCombo::default();
    m.gatilho(ModoCombo::Segurar, true, 0);
    assert_eq!(m.tick(&c, 0), None);
    assert!(!m.ativo());
}

#[test]
fn so_esperas_zero_nao_trava() {
    let c = combo(vec![Passo::Esperar { ms: 0 }, Passo::Esperar { ms: 0 }]);
    let mut m = MotorCombo::default();
    m.gatilho(ModoCombo::Segurar, true, 0);
    assert_eq!(m.tick(&c, 0), None);
    assert_eq!(m.tick(&c, 1), None);
}

#[test]
fn parar_desliga() {
    let mut m = MotorCombo::default();
    m.gatilho(ModoCombo::Alternar, true, 0);
    m.parar();
    assert!(!m.ativo());
}
