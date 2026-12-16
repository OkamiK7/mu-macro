//! Vigia das janelas do MU: percebe janela fechada e tela parada. Só lógica, sem Windows.
use serde::Serialize;

/// Largura e altura do retrato.
pub const RETRATO_W: u32 = 32;
pub const RETRATO_H: u32 = 18;
/// Diferença média (0..255) acima da qual a tela conta como mudada.
pub const LIMITE_MUDANCA: f32 = 2.0;
/// Tempo que a janela precisa ficar sumida antes do alerta.
pub const ESPERA_FECHADA_MS: u64 = 10_000;
/// Leituras seguidas de HP 0 antes do alerta de morte (uma só pode ser leitura errada).
pub const LEITURAS_MORTE: u32 = 2;

/// Reduz uma imagem BGRA (linha 0 em cima) a 32x18 tons de cinza: média de cada bloco.
pub fn retrato(bgra: &[u8], w: u32, h: u32) -> Vec<u8> {
    let mut saida = Vec::with_capacity((RETRATO_W * RETRATO_H) as usize);
    for by in 0..RETRATO_H {
        let (y0, y1) = (by * h / RETRATO_H, ((by + 1) * h / RETRATO_H).max(by * h / RETRATO_H + 1).min(h.max(1)));
        for bx in 0..RETRATO_W {
            let (x0, x1) = (bx * w / RETRATO_W, ((bx + 1) * w / RETRATO_W).max(bx * w / RETRATO_W + 1).min(w.max(1)));
            let (mut soma, mut n) = (0u64, 0u64);
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = ((y * w + x) * 4) as usize;
                    if let Some(px) = bgra.get(i..i + 3) {
                        // cinza ~ (R*3 + G*6 + B) / 10
                        soma += (px[2] as u64 * 3 + px[1] as u64 * 6 + px[0] as u64) / 10;
                        n += 1;
                    }
                }
            }
            saida.push(if n == 0 { 0 } else { (soma / n) as u8 });
        }
    }
    saida
}

/// Diferença média entre dois retratos (0..255). Tamanhos diferentes contam como tudo diferente.
pub fn diferenca(a: &[u8], b: &[u8]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 255.0;
    }
    let soma: u64 = a.iter().zip(b).map(|(x, y)| (*x as i32 - *y as i32).unsigned_abs() as u64).sum();
    soma as f32 / a.len() as f32
}

#[derive(Debug, Clone, PartialEq)]
pub struct Visto {
    pub hwnd: isize,
    pub titulo: String,
    pub minimizada: bool,
    pub retrato: Option<Vec<u8>>,
    /// HP lido do número na tela; `None` sem calibração ou sem leitura confiável.
    pub hp: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum EventoVigia {
    JanelaFechada { nome: String },
    TelaParada { nome: String, minutos: u32 },
    Morreu { nome: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub enum SituacaoJanela {
    Ok,
    Parada,
    Minimizada,
    Morto,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EstadoJanela {
    /// Para achar o print da janela (até o último antes de ela fechar).
    pub hwnd: isize,
    pub nome: String,
    pub situacao: SituacaoJanela,
    pub hp: Option<u32>,
}

#[derive(Debug)]
struct Rastreada {
    hwnd: isize,
    titulo: String,
    numero: u32,
    referencia: Option<Vec<u8>>,
    desde_mudou: u64,
    avisou_parada: bool,
    sumiu_em: Option<u64>,
    minimizada: bool,
    hp: Option<u32>,
    zeros_hp: u32,
    avisou_morte: bool,
}

impl Rastreada {
    fn nome(&self) -> String {
        format!("{} {}", self.titulo, self.numero)
    }
}

#[derive(Debug, Default)]
pub struct Vigia {
    janelas: Vec<Rastreada>,
}

fn titulo_limpo(t: &str) -> String {
    let t = t.trim();
    if t.is_empty() { "MU".into() } else { t.into() }
}

impl Vigia {
    pub fn new() -> Self {
        Vigia::default()
    }

    /// Um passo da vigia: `vistos` são as janelas do MU encontradas agora; `existe` pergunta ao
    /// Windows se uma janela ainda existe. Devolve os alertas a mandar.
    pub fn passo(&mut self, agora_ms: u64, vistos: &[Visto], existe: impl Fn(isize) -> bool, minutos_parada: u32) -> Vec<EventoVigia> {
        let mut eventos = Vec::new();
        let limite_parada = minutos_parada.max(1) as u64 * 60_000;

        let mut novos: Vec<&Visto> = vistos.iter().filter(|v| !self.janelas.iter().any(|j| j.hwnd == v.hwnd)).collect();
        novos.sort_by_key(|v| v.hwnd);
        for v in novos {
            let titulo = titulo_limpo(&v.titulo);
            let mut numero = 1;
            while self.janelas.iter().any(|j| j.titulo == titulo && j.numero == numero) {
                numero += 1;
            }
            self.janelas.push(Rastreada {
                hwnd: v.hwnd,
                titulo,
                numero,
                referencia: None,
                desde_mudou: agora_ms,
                avisou_parada: false,
                sumiu_em: None,
                minimizada: false,
                hp: None,
                zeros_hp: 0,
                avisou_morte: false,
            });
        }

        for j in self.janelas.iter_mut() {
            let Some(v) = vistos.iter().find(|v| v.hwnd == j.hwnd) else { continue };
            j.sumiu_em = None;
            j.minimizada = v.minimizada;
            j.hp = v.hp;
            match v.hp {
                Some(0) => {
                    j.zeros_hp += 1;
                    if j.zeros_hp >= LEITURAS_MORTE && !j.avisou_morte {
                        j.avisou_morte = true;
                        eventos.push(EventoVigia::Morreu { nome: j.nome() });
                    }
                }
                Some(_) => {
                    j.zeros_hp = 0;
                    j.avisou_morte = false;
                }
                None => {}
            }
            if v.minimizada {
                j.referencia = None;
                j.desde_mudou = agora_ms;
                j.avisou_parada = false;
                continue;
            }
            let Some(r) = &v.retrato else { continue };
            let mudou = j.referencia.as_ref().map(|refe| diferenca(refe, r) > LIMITE_MUDANCA).unwrap_or(true);
            if mudou {
                j.referencia = Some(r.clone());
                j.desde_mudou = agora_ms;
                j.avisou_parada = false;
            } else if !j.avisou_parada && agora_ms.saturating_sub(j.desde_mudou) >= limite_parada {
                j.avisou_parada = true;
                eventos.push(EventoVigia::TelaParada { nome: j.nome(), minutos: minutos_parada.max(1) });
            }
        }

        let mut i = 0;
        while i < self.janelas.len() {
            let j = &mut self.janelas[i];
            if vistos.iter().any(|v| v.hwnd == j.hwnd) {
                i += 1;
                continue;
            }
            let desde = *j.sumiu_em.get_or_insert(agora_ms);
            if agora_ms.saturating_sub(desde) >= ESPERA_FECHADA_MS && !existe(j.hwnd) {
                eventos.push(EventoVigia::JanelaFechada { nome: j.nome() });
                self.janelas.remove(i);
            } else {
                i += 1;
            }
        }
        eventos
    }

    /// Janelas vigiadas, na ordem em que apareceram.
    pub fn estado(&self) -> Vec<EstadoJanela> {
        self.janelas
            .iter()
            .map(|j| EstadoJanela {
                hwnd: j.hwnd,
                nome: j.nome(),
                hp: j.hp,
                situacao: if j.minimizada {
                    SituacaoJanela::Minimizada
                } else if j.avisou_morte {
                    SituacaoJanela::Morto
                } else if j.avisou_parada {
                    SituacaoJanela::Parada
                } else {
                    SituacaoJanela::Ok
                },
            })
            .collect()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const MIN: u64 = 60_000;

    fn img(valor: u8, w: u32, h: u32) -> Vec<u8> {
        let mut v = vec![valor; (w * h * 4) as usize];
        for px in v.chunks_exact_mut(4) {
            px[3] = 255;
        }
        v
    }

    fn ret(valor: u8) -> Option<Vec<u8>> {
        Some(vec![valor; (RETRATO_W * RETRATO_H) as usize])
    }

    fn visto(hwnd: isize, valor: u8) -> Visto {
        Visto { hwnd, titulo: "MU".into(), minimizada: false, retrato: ret(valor), hp: None }
    }

    fn com_hp(hwnd: isize, valor: u8, hp: Option<u32>) -> Visto {
        Visto { hp, ..visto(hwnd, valor) }
    }

    #[test]
    fn hp_zero_duas_vezes_avisa_morte_uma_vez() {
        let mut v = Vigia::new();
        assert!(v.passo(0, &[com_hp(1, 10, Some(1545))], |_| true, 3).is_empty());
        assert!(v.passo(2_000, &[com_hp(1, 11, Some(0))], |_| true, 3).is_empty());
        assert_eq!(v.passo(4_000, &[com_hp(1, 12, Some(0))], |_| true, 3), vec![EventoVigia::Morreu { nome: "MU 1".into() }]);
        assert_eq!(v.estado()[0].situacao, SituacaoJanela::Morto);
        assert!(v.passo(6_000, &[com_hp(1, 13, Some(0))], |_| true, 3).is_empty());
        // voltou com HP: pode avisar de novo na próxima morte
        assert!(v.passo(8_000, &[com_hp(1, 14, Some(1545))], |_| true, 3).is_empty());
        assert_eq!(v.estado()[0].hp, Some(1545));
        v.passo(10_000, &[com_hp(1, 15, Some(0))], |_| true, 3);
        assert_eq!(v.passo(12_000, &[com_hp(1, 16, Some(0))], |_| true, 3).len(), 1);
    }

    #[test]
    fn hp_sem_leitura_nao_avisa_nem_zera() {
        let mut v = Vigia::new();
        v.passo(0, &[com_hp(1, 10, Some(0))], |_| true, 3);
        assert!(v.passo(2_000, &[com_hp(1, 11, None)], |_| true, 3).is_empty());
        assert_eq!(v.passo(4_000, &[com_hp(1, 12, Some(0))], |_| true, 3).len(), 1);
    }

    #[test]
    fn morte_em_contas_diferentes_avisa_cada_uma() {
        let mut v = Vigia::new();
        let par = |hp1, hp2| [com_hp(1, 10, hp1), com_hp(2, 10, hp2)];
        v.passo(0, &par(Some(0), Some(900)), |_| true, 3);
        assert_eq!(v.passo(2_000, &par(Some(0), Some(0))[..], |_| true, 3), vec![EventoVigia::Morreu { nome: "MU 1".into() }]);
        assert_eq!(v.passo(4_000, &par(Some(0), Some(0))[..], |_| true, 3), vec![EventoVigia::Morreu { nome: "MU 2".into() }]);
    }

    #[test]
    fn retrato_de_imagem_branca_e_255() {
        assert!(retrato(&img(255, 64, 36), 64, 36).iter().all(|&v| v == 255));
    }

    #[test]
    fn retrato_tem_576_valores() {
        assert_eq!(retrato(&img(10, 800, 600), 800, 600).len(), 576);
        assert_eq!(retrato(&img(10, 10, 5), 10, 5).len(), 576);
    }

    #[test]
    fn diferenca_de_iguais_e_zero() {
        let a = ret(40).unwrap();
        assert_eq!(diferenca(&a, &a), 0.0);
        assert_eq!(diferenca(&a, &ret(50).unwrap()), 10.0);
        assert_eq!(diferenca(&a, &[1, 2]), 255.0);
    }

    #[test]
    fn janela_some_e_volta_rapido_nao_avisa() {
        let mut v = Vigia::new();
        assert!(v.passo(0, &[visto(1, 10)], |_| false, 3).is_empty());
        assert!(v.passo(5_000, &[], |_| false, 3).is_empty());
        assert!(v.passo(10_000, &[visto(1, 10)], |_| false, 3).is_empty());
        assert!(v.passo(20_000, &[visto(1, 11)], |_| false, 3).is_empty());
    }

    #[test]
    fn janela_some_e_nao_existe_por_10s_avisa_uma_vez() {
        let mut v = Vigia::new();
        v.passo(0, &[visto(1, 10)], |_| true, 3);
        assert!(v.passo(5_000, &[], |_| false, 3).is_empty());
        assert!(v.passo(10_000, &[], |_| false, 3).is_empty());
        assert_eq!(v.passo(15_000, &[], |_| false, 3), vec![EventoVigia::JanelaFechada { nome: "MU 1".into() }]);
        assert!(v.passo(20_000, &[], |_| false, 3).is_empty());
        assert!(v.estado().is_empty());
    }

    #[test]
    fn janela_some_mas_ainda_existe_nao_avisa() {
        let mut v = Vigia::new();
        v.passo(0, &[visto(1, 10)], |_| true, 3);
        for t in [5_000, 15_000, 60_000] {
            assert!(v.passo(t, &[], |_| true, 3).is_empty());
        }
        assert_eq!(v.passo(65_000, &[], |_| false, 3).len(), 1);
    }

    #[test]
    fn tela_igual_por_3_min_avisa_uma_vez() {
        let mut v = Vigia::new();
        v.passo(0, &[visto(1, 10)], |_| true, 3);
        assert!(v.passo(2 * MIN, &[visto(1, 11)], |_| true, 3).is_empty());
        assert_eq!(
            v.passo(3 * MIN, &[visto(1, 10)], |_| true, 3),
            vec![EventoVigia::TelaParada { nome: "MU 1".into(), minutos: 3 }]
        );
        assert_eq!(v.estado()[0].situacao, SituacaoJanela::Parada);
        assert!(v.passo(10 * MIN, &[visto(1, 10)], |_| true, 3).is_empty());
    }

    #[test]
    fn tela_volta_a_mudar_e_pode_avisar_de_novo() {
        let mut v = Vigia::new();
        v.passo(0, &[visto(1, 10)], |_| true, 3);
        assert_eq!(v.passo(3 * MIN, &[visto(1, 10)], |_| true, 3).len(), 1);
        assert!(v.passo(4 * MIN, &[visto(1, 100)], |_| true, 3).is_empty());
        assert_eq!(v.estado()[0].situacao, SituacaoJanela::Ok);
        assert!(v.passo(6 * MIN, &[visto(1, 100)], |_| true, 3).is_empty());
        assert_eq!(v.passo(7 * MIN, &[visto(1, 100)], |_| true, 3).len(), 1);
    }

    #[test]
    fn minimizada_nao_conta_como_parada() {
        let mut v = Vigia::new();
        v.passo(0, &[visto(1, 10)], |_| true, 3);
        let mini = Visto { minimizada: true, retrato: None, ..visto(1, 10) };
        assert!(v.passo(2 * MIN, &[mini.clone()], |_| true, 3).is_empty());
        assert!(v.passo(10 * MIN, &[mini], |_| true, 3).is_empty());
        assert_eq!(v.estado()[0].situacao, SituacaoJanela::Minimizada);
        assert!(v.passo(11 * MIN, &[visto(1, 10)], |_| true, 3).is_empty());
        assert_eq!(v.estado()[0].situacao, SituacaoJanela::Ok);
    }

    #[test]
    fn sem_retrato_nao_zera_nem_avisa() {
        let mut v = Vigia::new();
        v.passo(0, &[visto(1, 10)], |_| true, 3);
        let falha = Visto { retrato: None, ..visto(1, 10) };
        assert!(v.passo(2 * MIN, &[falha], |_| true, 3).is_empty());
        assert_eq!(v.passo(3 * MIN, &[visto(1, 10)], |_| true, 3).len(), 1);
    }

    #[test]
    fn dois_mu_iguais_viram_mu_1_e_mu_2() {
        let mut v = Vigia::new();
        v.passo(0, &[visto(20, 10), visto(7, 10)], |_| true, 3);
        let nomes: Vec<_> = v.estado().into_iter().map(|e| e.nome).collect();
        assert_eq!(nomes, vec!["MU 1", "MU 2"]);
    }

    #[test]
    fn nome_nao_pula_quando_outro_fecha() {
        let mut v = Vigia::new();
        v.passo(0, &[visto(1, 10), visto(2, 10), visto(3, 10)], |_| true, 3);
        v.passo(5_000, &[visto(1, 10), visto(3, 10)], |h| h != 2, 3);
        let ev = v.passo(15_000, &[visto(1, 10), visto(3, 10)], |h| h != 2, 3);
        assert_eq!(ev, vec![EventoVigia::JanelaFechada { nome: "MU 2".into() }]);
        let nomes: Vec<_> = v.estado().into_iter().map(|e| e.nome).collect();
        assert_eq!(nomes, vec!["MU 1", "MU 3"]);
        v.passo(20_000, &[visto(1, 10), visto(3, 10), visto(9, 10)], |_| true, 3);
        let nomes: Vec<_> = v.estado().into_iter().map(|e| e.nome).collect();
        assert_eq!(nomes, vec!["MU 1", "MU 3", "MU 2"]);
    }

    #[test]
    fn titulo_vazio_vira_mu() {
        let mut v = Vigia::new();
        v.passo(0, &[Visto { titulo: "  ".into(), ..visto(1, 10) }], |_| true, 3);
        assert_eq!(v.estado()[0].nome, "MU 1");
    }
}
