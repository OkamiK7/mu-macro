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

/// Cores medidas nos prints de morte do MU Alerta antigo: vidro cinza e um resto vermelho no fundo.
fn cristal_morto() -> Vec<Rgb> {
    let cinzas = [(21, 21, 21), (101, 100, 98), (39, 39, 38), (48, 47, 45), (66, 66, 66), (141, 141, 138)];
    let mut v: Vec<Rgb> = (0..24).map(|i| cinzas[i % cinzas.len()]).collect();
    v[0] = (81, 0, 1);
    v
}

#[test]
fn cristal_vazio_e_morte_mesmo_com_a_tela_escurecida() {
    assert_eq!(nivel(&cristal_morto()), None, "o nivel do combo não serve: vidro cinza vira 'sem leitura'");
    assert_eq!(hp_do_cristal(&cristal_morto()), Some(0));
    // na morte o jogo escurece a tela: vidro avermelhado escuro (print KamiK 13/12 19:41)
    assert_eq!(hp_do_cristal(&[(58, 36, 34); 24]), Some(0));
}

#[test]
fn cristal_com_vida_da_porcentagem() {
    let mut v = [V; 24];
    v[23] = (196, 175, 155); // número bege por cima
    v[22] = (196, 175, 155);
    assert_eq!(hp_do_cristal(&v), Some(91));
}

#[test]
fn tela_preta_ou_algo_por_cima_nao_e_morte() {
    assert_eq!(hp_do_cristal(&[(0, 0, 0); 24]), None);
    // painel marrom ou azul do jogo cobrindo o cristal: não pode virar morte
    assert_ne!(hp_do_cristal(&[(120, 80, 40); 24]), Some(0));
    assert_ne!(hp_do_cristal(&[(30, 50, 110); 24]), Some(0));
}
