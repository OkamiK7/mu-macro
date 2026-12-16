use mu_macro_core::leitura::*;
use mu_macro_core::perfil::*;

const V: Rgb = (200, 20, 20);
const ESCURO: Rgb = (40, 30, 30);
const BRANCO: Rgb = (230, 230, 230);

#[test]
fn cheia() {
    assert_eq!(nivel(&[V; 24]), Some(1.0));
}

#[test]
fn metade() {
    let mut a = vec![V; 12];
    a.extend(vec![ESCURO; 12]);
    assert_eq!(nivel(&a), Some(0.5));
}

#[test]
fn texto_branco_ignorado() {
    let mut a = vec![V; 10];
    a.extend(vec![BRANCO; 4]);
    a.extend(vec![V; 10]);
    assert_eq!(nivel(&a), Some(1.0));
}

#[test]
fn captura_preta_e_none() {
    assert_eq!(nivel(&[(0, 0, 0); 24]), None);
}

#[test]
fn muito_branco_e_none() {
    let mut a = vec![BRANCO; 14];
    a.extend(vec![V; 10]);
    assert_eq!(nivel(&a), None);
}

#[test]
fn vazio_e_none() {
    assert_eq!(nivel(&[]), None);
}

#[test]
fn pontos_do_fundo_ao_topo() {
    let b = Barra { recurso: Recurso::Hp, topo: (0.5, 0.1), fundo: (0.5, 0.9) };
    let p = pontos_barra(&b, 1000, 1000);
    assert_eq!(p.len(), AMOSTRAS);
    assert_eq!(p[0], (500, 900));
    assert_eq!(*p.last().unwrap(), (500, 100));
}

#[test]
fn pontos_ficam_dentro() {
    let b = Barra { recurso: Recurso::Hp, topo: (1.2, -0.3), fundo: (0.5, 0.9) };
    for (x, y) in pontos_barra(&b, 800, 600) {
        assert!(x < 800 && y < 600);
    }
}

#[test]
fn niveis_por_recurso() {
    let n = Niveis { hp: Some(0.3), sd: None, mana: Some(1.0) };
    assert_eq!(n.de(Recurso::Hp), Some(0.3));
    assert_eq!(n.de(Recurso::Sd), None);
    assert_eq!(Niveis::default().de(Recurso::Mana), None);
}

const PAINEL: Rgb = (70, 55, 35);

#[test]
fn painel_por_baixo_da_bola_e_none() {
    let mut a = vec![PAINEL; 12];
    a.extend(vec![V; 12]);
    assert_eq!(nivel(&a), None);
}

#[test]
fn painel_cobrindo_a_bola_toda_e_none() {
    assert_eq!(nivel(&[PAINEL; 24]), None);
}

#[test]
fn tooltip_escuro_por_baixo_do_liquido_e_none() {
    let mut a = vec![ESCURO; 12];
    a.extend(vec![V; 12]);
    assert_eq!(nivel(&a), None);
}

#[test]
fn um_brilho_no_meio_nao_estraga() {
    let mut a = vec![V; 24];
    a[8] = ESCURO;
    assert!(nivel(&a).unwrap() > 0.9);
}
