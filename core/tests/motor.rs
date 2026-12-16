use mu_macro_core::combo::Acao;
use mu_macro_core::leitura::Niveis;
use mu_macro_core::motor::*;
use mu_macro_core::perfil::*;
use mu_macro_core::teclas::{Codigo, Mods};

fn ent(t: u64, frente: bool, eventos: Vec<Evento>) -> Entrada {
    Entrada { agora_ms: t, mu_na_frente: frente, niveis: Niveis::default(), eventos }
}
fn desce(c: Codigo) -> Evento { Evento::Desceu(c, Mods::default()) }
fn sobe(c: Codigo) -> Evento { Evento::Subiu(c, Mods::default()) }

fn cfg_combo(espera: u32) -> Config {
    let mut c = Config::default();
    c.perfis[0].combo.passos = vec![Passo::Tecla { tecla: "1".into(), espera_ms: espera }];
    c
}

fn cfg_pocao() -> Config {
    let mut c = cfg_combo(100);
    let r = &mut c.perfis[0].pocoes.regras[0];
    r.ligado = true;
    r.tecla = "Q".into();
    c
}

#[test]
fn fora_da_frente_para_combo() {
    let mut c = cfg_combo(100);
    let mut m = Motor::new();
    let a = m.passo(&mut c, &ent(0, true, vec![desce(Codigo::MouseX2)]));
    assert_eq!(a, vec![Acao::Tecla("1".into())]);
    assert!(m.estado().combo_ativo);
    assert!(m.passo(&mut c, &ent(10, false, vec![])).is_empty());
    assert!(!m.estado().combo_ativo);
    assert!(m.estado().pausado);
    assert!(m.passo(&mut c, &ent(500, true, vec![])).is_empty());
    assert!(!m.estado().combo_ativo);
    assert!(!m.estado().pausado);
}

#[test]
fn eventos_fora_da_frente_ignorados() {
    let mut c = cfg_combo(100);
    let mut m = Motor::new();
    assert!(m.passo(&mut c, &ent(0, false, vec![desce(Codigo::MouseX2)])).is_empty());
    assert!(!m.estado().combo_ativo);
}

#[test]
fn limitador() {
    let mut c = cfg_combo(0);
    let mut m = Motor::new();
    let mut total = m.passo(&mut c, &ent(0, true, vec![desce(Codigo::MouseX2)])).len();
    for t in 1..1000 {
        total += m.passo(&mut c, &ent(t, true, vec![])).len();
    }
    assert!(total <= 20, "{total}");
    assert!(total >= 15, "{total}");
}

#[test]
fn parada_geral() {
    let mut c = cfg_pocao();
    let mut m = Motor::new();
    m.passo(&mut c, &ent(0, true, vec![desce(Codigo::MouseX2), desce(Codigo::MouseX1)]));
    assert!(m.estado().combo_ativo && m.estado().pocoes_ativas);
    m.passo(&mut c, &ent(10, true, vec![desce(Codigo::Vk(0x7B))]));
    assert!(!m.estado().combo_ativo && !m.estado().pocoes_ativas);
}

#[test]
fn pocoes_alterna() {
    let mut c = cfg_pocao();
    let mut m = Motor::new();
    let mut e = ent(0, true, vec![]);
    e.niveis.hp = Some(0.2);
    assert!(m.passo(&mut c, &e).is_empty());
    let mut e = ent(10, true, vec![desce(Codigo::MouseX1), sobe(Codigo::MouseX1)]);
    e.niveis.hp = Some(0.2);
    assert_eq!(m.passo(&mut c, &e), vec![Acao::Tecla("Q".into())]);
    let mut e = ent(5000, true, vec![desce(Codigo::MouseX1)]);
    e.niveis.hp = Some(0.2);
    assert!(m.passo(&mut c, &e).is_empty());
    assert!(!m.estado().pocoes_ativas);
}

#[test]
fn proximo_perfil() {
    let mut c = Config::default();
    c.perfis[0].atalhos.proximo_perfil = "F9".into();
    let mut p2 = Perfil::default();
    p2.nome = "Dois".into();
    p2.atalhos.proximo_perfil = "F9".into();
    c.perfis.push(p2);
    let mut m = Motor::new();
    m.passo(&mut c, &ent(0, true, vec![desce(Codigo::Vk(0x78))]));
    assert_eq!(c.perfil_ativo, 1);
    assert_eq!(m.estado().perfil_ativo, 1);
    m.passo(&mut c, &ent(10, true, vec![desce(Codigo::Vk(0x78))]));
    assert_eq!(c.perfil_ativo, 0);
}

#[test]
fn pocao_antes_do_combo() {
    let mut c = cfg_pocao();
    let mut m = Motor::new();
    let mut e = ent(0, true, vec![desce(Codigo::MouseX1), desce(Codigo::MouseX2)]);
    e.niveis.hp = Some(0.2);
    assert_eq!(m.passo(&mut c, &e), vec![Acao::Tecla("Q".into()), Acao::Tecla("1".into())]);
}

#[test]
fn combo_segurar_solta_para() {
    let mut c = cfg_combo(100);
    let mut m = Motor::new();
    m.passo(&mut c, &ent(0, true, vec![desce(Codigo::MouseX2)]));
    m.passo(&mut c, &ent(50, true, vec![sobe(Codigo::MouseX2)]));
    assert!(m.passo(&mut c, &ent(100, true, vec![])).is_empty());
}

#[test]
fn limitador_nao_pula_passos() {
    let mut c = Config::default();
    c.max_teclas_por_seg = 2;
    c.perfis[0].combo.passos = ["1", "2", "3"].iter().map(|t| Passo::Tecla { tecla: t.to_string(), espera_ms: 0 }).collect();
    let mut m = Motor::new();
    let mut seq = m.passo(&mut c, &ent(0, true, vec![desce(Codigo::MouseX2)]));
    for t in (10..3000).step_by(10) {
        seq.extend(m.passo(&mut c, &ent(t, true, vec![])));
    }
    let nomes: Vec<String> = seq.into_iter().map(|a| match a { Acao::Tecla(t) => t, _ => "?".into() }).collect();
    assert_eq!(nomes, vec!["1", "2", "3", "1", "2", "3"]);
}

#[test]
fn parada_geral_funciona_fora_da_frente() {
    let mut c = cfg_pocao();
    let mut m = Motor::new();
    m.passo(&mut c, &ent(0, true, vec![desce(Codigo::MouseX1)]));
    assert!(m.estado().pocoes_ativas);
    m.passo(&mut c, &ent(10, false, vec![desce(Codigo::Vk(0x7B))]));
    assert!(!m.estado().pocoes_ativas);
}

#[test]
fn parada_geral_funciona_segurando_ctrl() {
    let mut c = cfg_pocao();
    let mut m = Motor::new();
    m.passo(&mut c, &ent(0, true, vec![desce(Codigo::MouseX1)]));
    let ctrl = Mods { ctrl: true, ..Mods::default() };
    m.passo(&mut c, &ent(10, true, vec![Evento::Desceu(Codigo::Vk(0x7B), ctrl)]));
    assert!(!m.estado().pocoes_ativas);
}
