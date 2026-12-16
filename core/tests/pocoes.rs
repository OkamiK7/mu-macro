use mu_macro_core::leitura::Niveis;
use mu_macro_core::perfil::*;
use mu_macro_core::pocoes::*;

fn cfg(ordem: &[Recurso]) -> Pocoes {
    let teclas = |r: Recurso| match r { Recurso::Hp => "Q", Recurso::Sd => "R", Recurso::Mana => "W" };
    Pocoes {
        regras: ordem.iter().map(|&r| RegraPocao { recurso: r, ligado: true, limite_pct: 50, tecla: teclas(r).into(), espera_min_ms: 1000 }).collect(),
        gatilho: "X1".into(),
        queda_brusca_pct: 25,
    }
}

fn n(hp: Option<f32>, sd: Option<f32>, mana: Option<f32>) -> Niveis { Niveis { hp, sd, mana } }

#[test]
fn hp_abaixo_toma() {
    let mut m = MotorPocoes::default();
    assert_eq!(m.decidir(&cfg(&[Recurso::Hp]), 0, &n(Some(0.3), None, None)), Some("Q".into()));
}

#[test]
fn respeita_espera() {
    let c = cfg(&[Recurso::Hp]);
    let mut m = MotorPocoes::default();
    let lo = n(Some(0.3), None, None);
    assert!(m.decidir(&c, 10_000, &lo).is_some());
    assert_eq!(m.decidir(&c, 10_500, &lo), None);
    assert_eq!(m.decidir(&c, 11_000, &lo), Some("Q".into()));
}

#[test]
fn prioridade() {
    let mut m = MotorPocoes::default();
    assert_eq!(m.decidir(&cfg(&[Recurso::Sd, Recurso::Hp]), 0, &n(Some(0.3), Some(0.2), None)), Some("R".into()));
}

#[test]
fn queda_brusca_passa_na_frente() {
    let c = cfg(&[Recurso::Sd, Recurso::Hp]);
    let mut m = MotorPocoes::default();
    // SD cheio em t=0: nada a fazer, mas guarda o HP de 0.9.
    assert_eq!(m.decidir(&c, 0, &n(Some(0.9), Some(0.9), None)), None);
    assert_eq!(m.decidir(&c, 200, &n(Some(0.4), Some(0.2), None)), Some("Q".into()));
}

#[test]
fn queda_lenta_mantem_ordem() {
    let c = cfg(&[Recurso::Sd, Recurso::Hp]);
    let mut m = MotorPocoes::default();
    assert_eq!(m.decidir(&c, 0, &n(Some(0.9), Some(0.9), None)), None);
    assert_eq!(m.decidir(&c, 2000, &n(Some(0.4), Some(0.2), None)), Some("R".into()));
}

#[test]
fn nivel_none_nunca_toma() {
    let mut m = MotorPocoes::default();
    assert_eq!(m.decidir(&cfg(&[Recurso::Hp, Recurso::Sd, Recurso::Mana]), 0, &n(None, None, None)), None);
}

#[test]
fn tecla_vazia_ignora() {
    let mut c = cfg(&[Recurso::Hp]);
    c.regras[0].tecla = "".into();
    assert_eq!(MotorPocoes::default().decidir(&c, 0, &n(Some(0.1), None, None)), None);
}

#[test]
fn desligada_ignora() {
    let mut c = cfg(&[Recurso::Hp]);
    c.regras[0].ligado = false;
    assert_eq!(MotorPocoes::default().decidir(&c, 0, &n(Some(0.1), None, None)), None);
}

#[test]
fn exatamente_no_limite_nao_toma() {
    assert_eq!(MotorPocoes::default().decidir(&cfg(&[Recurso::Hp]), 0, &n(Some(0.5), None, None)), None);
}

#[test]
fn zerar_esquece_usos() {
    let c = cfg(&[Recurso::Hp]);
    let mut m = MotorPocoes::default();
    let lo = n(Some(0.3), None, None);
    assert!(m.decidir(&c, 5000, &lo).is_some());
    m.zerar();
    assert!(m.decidir(&c, 5100, &lo).is_some());
}

#[test]
fn queda_em_varias_leituras_conta() {
    let c = cfg(&[Recurso::Sd, Recurso::Hp]);
    let mut m = MotorPocoes::default();
    let mut t = 0;
    for hp in [0.9, 0.85, 0.8, 0.75, 0.7, 0.65] {
        assert_eq!(m.decidir(&c, t, &n(Some(hp), Some(0.9), None)), None);
        t += 50;
    }
    // 250 ms depois do 0.9, HP em 0.4 com SD também baixo: HP primeiro.
    assert_eq!(m.decidir(&c, t, &n(Some(0.4), Some(0.2), None)), Some("Q".into()));
}
