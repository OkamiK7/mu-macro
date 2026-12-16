use mu_macro_core::perfil::*;
use mu_macro_core::teclas::*;

#[test]
fn nomes_de_tecla() {
    assert_eq!(vk("F12"), Some(0x7B));
    assert_eq!(vk("q"), Some(0x51));
    assert_eq!(vk("Num5"), Some(0x65));
    assert_eq!(vk("1"), Some(0x31));
    assert_eq!(vk("Space"), Some(0x20));
    assert_eq!(vk("Banana"), None);
    assert_eq!(vk(""), None);
}

#[test]
fn parse_com_modificador() {
    let g = parse_gatilho("ctrl+F7").unwrap();
    assert_eq!(g.codigo, Codigo::Vk(0x76));
    assert!(g.mods.ctrl && !g.mods.alt && !g.mods.shift);
}

#[test]
fn parse_mouse() {
    assert_eq!(parse_gatilho("X2").unwrap().codigo, Codigo::MouseX2);
    assert_eq!(parse_gatilho("x1").unwrap().codigo, Codigo::MouseX1);
}

#[test]
fn parse_invalido() {
    assert!(parse_gatilho("").is_err());
    assert!(parse_gatilho("Ctrl+").is_err());
    assert!(parse_gatilho("Banana").is_err());
}

#[test]
fn casa_exige_modificador() {
    let g = parse_gatilho("Ctrl+F7").unwrap();
    assert!(!casa(&g, Codigo::Vk(0x76), Mods::default()));
    assert!(casa(&g, Codigo::Vk(0x76), Mods { ctrl: true, ..Default::default() }));
    let x = parse_gatilho("X1").unwrap();
    assert!(casa(&x, Codigo::MouseX1, Mods { shift: true, ..Default::default() }));
    assert!(!casa(&x, Codigo::MouseX2, Mods::default()));
}

#[test]
fn validar_usa_parse() {
    let mut c = Config::default();
    c.perfis[0].combo.gatilho = "Banana".into();
    assert!(validar(&c).is_err());
    let mut c = Config::default();
    c.perfis[0].combo.gatilho = "x1".into();
    c.perfis[0].pocoes.gatilho = "X1".into();
    assert!(validar(&c).unwrap_err().contains("repetido"));
    let mut c = Config::default();
    c.perfis[0].combo.gatilho = "ctrl+f7".into();
    c.perfis[0].pocoes.gatilho = "Ctrl+F7".into();
    assert!(validar(&c).is_err());
}
