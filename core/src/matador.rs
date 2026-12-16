//! Quem matou: a frase "X KILLED Y" que o jogo mostra no meio de baixo da tela, e o banco de
//! nomes aprendido com essas frases. Quem mata é sempre um player (morte para mob do spot não
//! mostra frase); a vítima pode ser um player ou um boss/mob de evento ("xyter KILLED Hydra").
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Kill {
    pub matador: String,
    pub vitima: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Causa {
    /// Morto por um player (nome lido na frase).
    Player(String),
    /// Morto por um boss ou mob de evento que está no banco.
    Mob(String),
    /// Sem frase: morreu para os mobs do spot.
    Spot,
}

/// Faixa da frase na janela, em fração (x0, y0, x1, y1): a mesma do MU Alerta antigo.
pub const REGIAO_FRASE: (f32, f32, f32, f32) = (0.3573, 0.7968, 0.6191, 0.9212);

/// Nome à prova dos erros comuns do OCR (I/l/1, O/0, maiúsculas, símbolos).
fn normalizar(n: &str) -> String {
    n.to_lowercase()
        .chars()
        .map(|c| match c {
            'l' | '1' | '|' | '!' => 'i',
            '0' => 'o',
            '5' | '$' => 's',
            c => c,
        })
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// De 0 a 1, pela distância de edição entre os nomes normalizados.
pub fn semelhanca(a: &str, b: &str) -> f32 {
    let (a, b): (Vec<char>, Vec<char>) = (normalizar(a).chars().collect(), normalizar(b).chars().collect());
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let mut ant: Vec<usize> = (0..=b.len()).collect();
    for i in 1..=a.len() {
        let mut lin = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let troca = ant[j - 1] + usize::from(a[i - 1] != b[j - 1]);
            lin[j] = troca.min(ant[j] + 1).min(lin[j - 1] + 1);
        }
        ant = lin;
    }
    1.0 - ant[b.len()] as f32 / a.len().max(b.len()) as f32
}

/// A vítima vem com o ícone da guild lido como uma letra antes do nome ("BKamiK", "BOLordK").
pub fn eh_o_personagem(vitima: &str, personagem: &str) -> bool {
    let sem_icone: String = vitima.chars().skip(1).collect();
    semelhanca(vitima, personagem).max(semelhanca(&sem_icone, personagem)) >= 0.75
}

fn limpar(t: &str) -> &str {
    t.trim_matches(|c: char| !c.is_alphanumeric())
}

/// "X KILLED Y" nas linhas lidas. Aceita o OCR trocando letras de "KILLED"; a vítima pode ter
/// espaços (mob de evento) e vir com o ícone da guild lido como lixo antes do nome.
pub fn achar_kills(linhas: &[String]) -> Vec<Kill> {
    let mut kills = Vec::new();
    for linha in linhas {
        let toks: Vec<&str> = linha.split_whitespace().map(limpar).filter(|t| !t.is_empty()).collect();
        for i in 1..toks.len() {
            if semelhanca(toks[i], "killed") < 0.8 {
                continue;
            }
            let matador = toks[i - 1];
            let vitima: Vec<&str> = toks[i + 1..].iter().copied().filter(|t| t.chars().count() >= 2).collect();
            if matador.chars().count() >= 2 && !vitima.is_empty() {
                kills.push(Kill { matador: matador.to_string(), vitima: vitima.join(" ") });
            }
            break;
        }
    }
    kills
}

/// Nome de personagem do MU: só letras e números. "FEI-PS" é o OCR errando "FELPS".
pub fn nome_valido(n: &str) -> bool {
    !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric())
}

/// Troca o matador com caractere impossível pelo nome mais parecido de uma segunda leitura da
/// mesma frase (outro tratamento da imagem). Nessa leitura o nome pode vir colado no "KILLED"
/// ("FELPSklLLkO"), por isso compara também os começos de cada palavra.
pub fn corrigir_matador(kills: &mut [Kill], outra_leitura: &[String]) {
    let candidatos: Vec<String> = outra_leitura
        .iter()
        .flat_map(|l| l.split_whitespace().map(limpar).map(String::from).collect::<Vec<_>>())
        .flat_map(|t| (2..=t.chars().count().min(10)).map(move |n| t.chars().take(n).collect::<String>()))
        .filter(|c| nome_valido(c))
        .collect();
    for k in kills.iter_mut().filter(|k| !nome_valido(&k.matador)) {
        let melhor = candidatos.iter().map(|c| (semelhanca(c, &k.matador), c)).fold(None, |m: Option<(f32, &String)>, x| match m {
            Some(a) if a.0 >= x.0 => Some(a),
            _ => Some(x),
        });
        if let Some((_, c)) = melhor.filter(|(s, _)| *s >= 0.75) {
            k.matador = c.clone();
        }
    }
}

/// Nomes vistos nas frases: quantas vezes cada um matou (players) e quantas foi vítima sem ser
/// um dos seus personagens (boss/mob de evento, ou um player que morreu para outro).
/// Fica em Documentos\MU Macro\banco_nomes.json e pode ser editado à mão.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Banco {
    #[serde(default)]
    pub mobs: BTreeMap<String, u32>,
    #[serde(default)]
    pub players: BTreeMap<String, u32>,
    /// Bosses e mobs de evento do site do servidor, baixados da nuvem: morte para eles não avisa.
    #[serde(default)]
    pub eventos: Vec<String>,
}

/// Bosses de evento já vistos no servidor, para o banco não começar vazio.
const MOBS_CONHECIDOS: &[&str] = &["Hydra"];

impl Banco {
    pub fn novo() -> Banco {
        let conhecidos = || MOBS_CONHECIDOS.iter().map(|m| m.to_string());
        Banco { mobs: conhecidos().map(|m| (m, 1)).collect(), eventos: conhecidos().collect(), ..Banco::default() }
    }

    fn chave<'a>(mapa: &'a BTreeMap<String, u32>, nome: &str) -> Option<&'a String> {
        mapa.keys().filter(|k| semelhanca(k, nome) >= 0.85).max_by(|a, b| semelhanca(a, nome).total_cmp(&semelhanca(b, nome)))
    }

    fn contar(mapa: &mut BTreeMap<String, u32>, nome: &str) {
        let k = Self::chave(mapa, nome).cloned().unwrap_or_else(|| nome.to_string());
        *mapa.entry(k).or_insert(0) += 1;
    }

    /// Guarda uma frase lida. `meus`: nomes dos seus personagens (não entram no banco).
    pub fn aprender(&mut self, k: &Kill, meus: &[String]) {
        Self::contar(&mut self.players, &k.matador);
        if !meus.iter().any(|m| eh_o_personagem(&k.vitima, m)) {
            Self::contar(&mut self.mobs, &k.vitima);
        }
    }

    /// Boss/mob de evento: está na lista do servidor. Nome igual (a normalização já cobre os erros
    /// I/l/1 e O/0 do OCR), ou igual à última palavra, porque o matador lido é só a palavra antes
    /// de "KILLED" ("Ice Queen KILLED X" dá "Queen"). As contagens do banco não decidem: a lista
    /// "mobs" também tem players que você viu morrer.
    pub fn eh_mob(&self, nome: &str) -> bool {
        self.eventos.iter().any(|e| {
            let ultima = e.rsplit(' ').next().unwrap_or(e);
            semelhanca(e, nome) == 1.0 || semelhanca(ultima, nome) == 1.0
        })
    }
}

/// O que matou `personagem`, pelas frases lidas nos últimos segundos.
pub fn classificar(kills: &[Kill], personagem: &str, banco: &Banco) -> Causa {
    match kills.iter().rev().find(|k| eh_o_personagem(&k.vitima, personagem)) {
        Some(k) if banco.eh_mob(&k.matador) => Causa::Mob(k.matador.clone()),
        Some(k) => Causa::Player(k.matador.clone()),
        None => Causa::Spot,
    }
}

/// Título do Last MU: "MU LAST PvP - [Valhalla - PvP 01] [KamiK] ..." -> "KamiK".
pub fn personagem_do_titulo(titulo: &str) -> Option<String> {
    let partes: Vec<&str> = titulo.split('[').skip(1).filter_map(|p| p.split(']').next()).collect();
    partes.get(1).map(|p| p.trim()).filter(|p| !p.is_empty() && !p.contains(' ')).map(str::to_string)
}

/// "... | Debenter (67,91) | 16/12/2026 - 16:25" -> "Debenter": o trecho com as coordenadas.
pub fn mapa_do_titulo(titulo: &str) -> Option<String> {
    titulo.split('|').skip(1).find_map(|parte| {
        let (mapa, resto) = parte.split_once('(')?;
        let mapa = mapa.trim();
        (!mapa.is_empty() && resto.contains(',') && resto.contains(')')).then(|| mapa.to_string())
    })
}

#[cfg(test)]
mod testes {
    use super::*;

    fn l(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn le_a_frase_mesmo_com_erros_do_ocr() {
        let k = achar_kills(&l(&["XiTeR KILLED & KamiK", "xyter KIlLED Hydra", "Entry to Devil Square"]));
        assert_eq!(k, vec![
            Kill { matador: "XiTeR".into(), vitima: "KamiK".into() },
            Kill { matador: "xyter".into(), vitima: "Hydra".into() },
        ]);
        let k = achar_kills(&l(&["Fulano K1LLED Red Dragon"]));
        assert_eq!(k[0].vitima, "Red Dragon");
    }

    #[test]
    fn player_mob_de_evento_ou_spot() {
        let mut b = Banco::novo();
        let meus = l(&["KamiK"]);
        for k in achar_kills(&l(&["xyter KILLED Hydra", "abc KILLED Hydra", "XiTeR KILLED KamiK"])) {
            b.aprender(&k, &meus);
        }
        assert!(b.eh_mob("Hydra") && !b.eh_mob("XiTeR"));
        assert!(!b.mobs.contains_key("KamiK"), "os seus personagens não entram no banco");
        // a frase do boss não é a sua morte
        assert_eq!(classificar(&achar_kills(&l(&["xyter KILLED Hydra"])), "KamiK", &b), Causa::Spot);
        assert_eq!(classificar(&achar_kills(&l(&["XiTeR KILLED Kamik"])), "KamiK", &b), Causa::Player("XiTeR".into()));
        assert_eq!(classificar(&achar_kills(&l(&["Hydra KILLED KamiK"])), "KamiK", &b), Causa::Mob("Hydra".into()));
        assert_eq!(classificar(&[], "KamiK", &b), Causa::Spot);
        // player visto morrendo mais do que matando continua player
        for k in achar_kills(&l(&["XiTeR KILLED Alef", "XiTeR KILLED Alef"])) {
            b.aprender(&k, &meus);
        }
        assert_eq!(classificar(&achar_kills(&l(&["Alef KILLED BKamiK"])), "KamiK", &b), Causa::Player("Alef".into()));
        // nome parecido com o de um boss não é boss; boss de duas palavras é boss
        b.eventos = vec!["Dragon".into(), "Ice Queen".into(), "Hydra".into()];
        assert_eq!(classificar(&achar_kills(&l(&["Dragon1 KILLED BKamiK"])), "KamiK", &b), Causa::Player("Dragon1".into()));
        assert_eq!(classificar(&achar_kills(&l(&["Ice Queen KILLED BKamiK"])), "KamiK", &b), Causa::Mob("Queen".into()));
        // print real de 16/12/2026: "FELPS KILLED DKdarK" lido como "FEI-PS"; a leitura em cinza
        // acerta o nome mas cola no KILLED
        let mut ks = achar_kills(&l(&["FEI-PS KILLED EOKdarK.."]));
        corrigir_matador(&mut ks, &l(&["FELPSklLLkO"]));
        assert_eq!(ks[0].matador, "FELPS");
        // nome já válido não muda, e sem candidato parecido fica como veio
        let mut ks = achar_kills(&l(&["XiTeR KILLED BKamiK"]));
        corrigir_matador(&mut ks, &l(&["FELPSklLLkO"]));
        assert_eq!(ks[0].matador, "XiTeR");
        let mut ks = achar_kills(&l(&["FEI-PS KILLED BKamiK"]));
        corrigir_matador(&mut ks, &l(&["Hydra"]));
        assert_eq!(ks[0].matador, "FEI-PS");
        // lista do site: mesmo sem nunca ter visto o Gorgon, ele é boss (e o OCR pode errar uma letra)
        b.eventos = vec!["Gorgon".into(), "Ice Queen".into()];
        assert_eq!(classificar(&achar_kills(&l(&["Gorg0n KILLED BKamiK"])), "KamiK", &b), Causa::Mob("Gorg0n".into()));
        // linhas reais do OCR do Windows nos prints de morte do MU Alerta
        assert_eq!(classificar(&achar_kills(&l(&["XiTeR. KILLED BOLordK.."])), "DLordK", &b), Causa::Player("XiTeR".into()));
        assert_eq!(classificar(&achar_kills(&l(&["220M KILLED BKamiK..", "Mitsutü KILLED B Saruman"])), "KamiK", &b), Causa::Player("220M".into()));
        assert_eq!(classificar(&achar_kills(&l(&["XiTeR. KILLED BOLordK.."])), "KamiK", &b), Causa::Spot);
    }

    #[test]
    fn nome_e_mapa_do_titulo() {
        let t = "MU LAST PvP - [Valhalla - PvP 01] [KamiK] Com 1 | Karutan (36,167)";
        assert_eq!(personagem_do_titulo(t).as_deref(), Some("KamiK"));
        assert_eq!(mapa_do_titulo(t).as_deref(), Some("Karutan"));
        assert_eq!(personagem_do_titulo("MU Online - LAST PvP"), None);
        assert_eq!(mapa_do_titulo("MU Online"), None);
        // título real do Last PvP (16/12/2026)
        let real = "MU LAST PvP - [Valhalla - PvP 01] [KamiK] Common OLDTIMES [426 + 0] | Debenter (67,91) | 16/12/2026 - 16:25";
        assert_eq!(personagem_do_titulo(real).as_deref(), Some("KamiK"));
        assert_eq!(mapa_do_titulo(real).as_deref(), Some("Debenter"));
    }
}
