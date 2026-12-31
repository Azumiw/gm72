//! Quem é o usuário numa partida, pelo nick que ele informou.
//!
//! O app nunca decide sozinho: um nick que se repete no histórico só vira uma
//! pergunta na tela, e quem não usa nick continua com tudo igual.

use serde::{Deserialize, Serialize};

use crate::openings::Side;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Site {
    Chesscom,
    Lichess,
}

impl Site {
    pub const ALL: [Site; 2] = [Site::Chesscom, Site::Lichess];

    /// Do campo `Site` do PGN: no Lichess é o endereço da partida; no Chess.com, o nome dele.
    fn of(text: &str) -> Option<Self> {
        let text = text.to_lowercase();
        if text.contains("lichess.org") {
            Some(Self::Lichess)
        } else if text.contains("chess.com") {
            Some(Self::Chesscom)
        } else {
            None
        }
    }
}

/// O que basta saber de uma partida para reconhecer os jogadores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Players {
    pub white: String,
    pub black: String,
    pub site: String,
}

/// Os nicks e o que a pessoa já respondeu, dentro de `settings.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Player {
    pub chesscom: String,
    pub lichess: String,
    /// A janela da primeira vez já foi respondida.
    pub asked: bool,
    /// "Não quero usar nick": não pergunta mais, em nenhum dos sites.
    pub never: bool,
    /// Nicks que não são dela.
    pub refused: Vec<String>,
    /// Sites em que ela apagou o nick: apagar não faz a pergunta voltar.
    pub silenced: Vec<Site>,
}

/// Uma pergunta para a tela da partida: "Você é fulano?".
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct NickQuestion {
    pub site: Site,
    /// Dois, quando os dois jogadores se repetem, como numa revanche.
    pub names: Vec<String>,
}

/// Quantas partidas um nick precisa ter para virar pergunta.
const REPEATED: usize = 2;

impl Player {
    pub fn nick(&self, site: Site) -> &str {
        match site {
            Site::Chesscom => &self.chesscom,
            Site::Lichess => &self.lichess,
        }
    }

    pub fn has_nick(&self) -> bool {
        Site::ALL.iter().any(|&site| !self.nick(site).is_empty())
    }

    /// Arruma o que a tela mandou e nota os nicks apagados em relação a `before`.
    pub fn tidy(&mut self, before: &Player) {
        self.chesscom = self.chesscom.trim().to_owned();
        self.lichess = self.lichess.trim().to_owned();
        for site in Site::ALL {
            let erased = !before.nick(site).is_empty() && self.nick(site).is_empty();
            if erased && !self.silenced.contains(&site) {
                self.silenced.push(site);
            }
        }
    }

    /// O lado da pessoa, se ela é um dos jogadores.
    pub fn side_in(&self, players: &Players) -> Option<Side> {
        if let Some(side) = side_against_the_app(players) {
            return Some(side);
        }
        let site = Site::of(&players.site);
        let is_me = |name: &str| {
            Site::ALL
                .iter()
                // Sem site conhecido, a partida pode ser de qualquer um dos dois.
                .filter(|&&other| site.is_none_or(|site| site == other))
                .any(|&site| !self.nick(site).is_empty() && same_nick(self.nick(site), name))
        };
        match (is_me(&players.white), is_me(&players.black)) {
            (true, false) => Some(Side::White),
            (false, true) => Some(Side::Black),
            // Os dois nicks da pessoa, um contra o outro: não há um lado dela.
            _ => None,
        }
    }

    /// Se vale perguntar quem é a pessoa em `current`. `analyzed` são as partidas
    /// do histórico, incluindo ela; reanalisar não cria outra.
    pub fn question(&self, current: &Players, analyzed: &[Players]) -> Option<NickQuestion> {
        let site = Site::of(&current.site)?;
        if self.never || !self.nick(site).is_empty() || self.silenced.contains(&site) {
            return None;
        }
        let names: Vec<String> = [&current.white, &current.black]
            .into_iter()
            .filter(|name| is_a_person(name) && !self.refused.iter().any(|refused| same_nick(refused, name)))
            .filter(|name| games_of(name, site, analyzed) >= REPEATED)
            .cloned()
            .collect();
        (!names.is_empty()).then_some(NickQuestion { site, names })
    }
}

/// O nick que mais se repete num site, para já vir preenchido na primeira vez.
/// `None` se dois empatam: escolher um seria adivinhar.
pub fn most_repeated(site: Site, analyzed: &[Players]) -> Option<String> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for players in analyzed.iter().filter(|players| Site::of(&players.site) == Some(site)) {
        for name in [&players.white, &players.black].into_iter().filter(|name| is_a_person(name)) {
            match counts.iter_mut().find(|(other, _)| same_nick(other, name)) {
                Some((_, count)) => *count += 1,
                None => counts.push((name.clone(), 1)),
            }
        }
    }
    let most = counts.iter().map(|(_, count)| *count).max().filter(|&count| count >= REPEATED)?;
    let mut leaders = counts.into_iter().filter(|(_, count)| *count == most);
    let (name, _) = leaders.next()?;
    leaders.next().is_none().then_some(name)
}

fn games_of(name: &str, site: Site, analyzed: &[Players]) -> usize {
    analyzed
        .iter()
        .filter(|players| Site::of(&players.site) == Some(site))
        .filter(|players| same_nick(&players.white, name) || same_nick(&players.black, name))
        .count()
}

fn same_nick(one: &str, other: &str) -> bool {
    one.trim().to_lowercase() == other.trim().to_lowercase()
}

/// Uma partida jogada aqui dentro. Ela é salva com "Você" ou "You", conforme o idioma.
/// O lado da pessoa numa partida jogada aqui dentro. Ela é salva com "Você" ou
/// "You", conforme o idioma.
pub fn side_against_the_app(players: &Players) -> Option<Side> {
    let is_you = |name: &str| ["Você", "You"].contains(&name);
    let is_engine = |name: &str| name.starts_with("Stockfish (");
    if !players.site.is_empty() {
        return None;
    }
    if is_you(&players.white) && is_engine(&players.black) {
        Some(Side::White)
    } else if is_engine(&players.white) && is_you(&players.black) {
        Some(Side::Black)
    } else {
        None
    }
}

/// Falso para nomes que não são de ninguém: vazio, anônimo ou o computador do site.
fn is_a_person(name: &str) -> bool {
    let name = name.trim().to_lowercase();
    let nobody = ["", "?", "anonymous", "anônimo", "unknown", "nn", "n.n.", "white", "black"];
    let computers = ["stockfish", "lichess ai", "computer", "komodo"];
    // Visitantes do Chess.com ganham um número novo a cada vez.
    let guest = name.strip_prefix("guest").is_some_and(|rest| rest.chars().all(|c| c.is_ascii_digit()));
    !nobody.contains(&name.as_str())
        && !computers.iter().any(|computer| name.starts_with(computer))
        && !name.ends_with("-bot")
        && !guest
}

#[cfg(test)]
mod tests {
    use super::*;

    const LICHESS: &str = "https://lichess.org/abcd1234";

    fn game(white: &str, black: &str, site: &str) -> Players {
        Players { white: white.into(), black: black.into(), site: site.into() }
    }

    fn names(question: Option<NickQuestion>) -> Vec<String> {
        question.map(|question| question.names).unwrap_or_default()
    }

    #[test]
    fn finds_the_side_of_the_person() {
        let me = Player { lichess: "Ana_1".into(), chesscom: "Bia".into(), ..Default::default() };
        assert_eq!(me.side_in(&game(" ana_1 ", "x", LICHESS)), Some(Side::White));
        assert_eq!(me.side_in(&game("x", "ANA_1", LICHESS)), Some(Side::Black));
        // O nick inteiro, e só no site dele.
        assert_eq!(me.side_in(&game("ana_12", "x", LICHESS)), None);
        assert_eq!(me.side_in(&game("Ana_1", "x", "Chess.com")), None);
        // Sem site, vale qualquer um dos dois.
        assert_eq!(me.side_in(&game("x", "bia", "")), Some(Side::Black));
        assert_eq!(me.side_in(&game("Ana_1", "Bia", "")), None);
        assert_eq!(Player::default().side_in(&game("", "x", "")), None);
    }

    #[test]
    fn asks_on_the_second_game_of_the_same_site() {
        let me = Player::default();
        let current = game("Ana", "Bia", LICHESS);
        assert_eq!(me.question(&current, std::slice::from_ref(&current)), None);
        // De outro site não conta.
        assert_eq!(me.question(&current, &[current.clone(), game("Ana", "Caio", "Chess.com")]), None);
        let games = [current.clone(), game("Caio", "ana", LICHESS)];
        assert_eq!(names(me.question(&current, &games)), ["Ana"]);
        let rematch = [current.clone(), game("Bia", "Ana", LICHESS)];
        assert_eq!(names(me.question(&current, &rematch)), ["Ana", "Bia"]);
    }

    #[test]
    fn each_answer_is_respected() {
        let current = game("Ana", "Bia", LICHESS);
        let games = [current.clone(), game("Bia", "Ana", LICHESS)];
        let ask = |me: &Player| names(me.question(&current, &games));
        assert_eq!(ask(&Player { refused: vec!["ana".into()], ..Default::default() }), ["Bia"]);
        assert!(ask(&Player { never: true, ..Default::default() }).is_empty());
        assert!(ask(&Player { lichess: "Caio".into(), ..Default::default() }).is_empty());
        assert_eq!(ask(&Player { chesscom: "Caio".into(), ..Default::default() }).len(), 2);

        let mut erased = Player { lichess: "  ".into(), ..Default::default() };
        erased.tidy(&Player { lichess: "Ana".into(), ..Default::default() });
        assert!(ask(&erased).is_empty());
    }

    #[test]
    fn games_against_the_app_are_known_and_never_ask() {
        let current = game("Stockfish (Iniciante)", "Você", "");
        let me = Player::default();
        assert_eq!(me.side_in(&current), Some(Side::Black));
        assert_eq!(me.side_in(&game("You", "Stockfish (Beginner)", "")), Some(Side::White));
        assert_eq!(me.question(&current, &[current.clone(), current.clone()]), None);
        assert_eq!(me.side_in(&game("You", "Stockfish (Beginner)", LICHESS)), None);
    }

    #[test]
    fn nobody_never_becomes_a_suggestion() {
        for name in [
            "",
            "?",
            "Anonymous",
            "lichess AI level 3",
            "Stockfish 17",
            "Martin-BOT",
            "Guest123",
            "Computer4",
        ] {
            let current = game(name, "Ana", LICHESS);
            let found = names(Player::default().question(&current, &[current.clone(), current.clone()]));
            assert_eq!(found, ["Ana"], "{name}");
        }
    }

    #[test]
    fn fills_in_only_a_clear_leader() {
        let one = game("Ana", "Bia", LICHESS);
        let other = game("Caio", "ana", LICHESS);
        assert_eq!(most_repeated(Site::Lichess, std::slice::from_ref(&one)), None);
        assert_eq!(most_repeated(Site::Lichess, &[one.clone(), other]).as_deref(), Some("Ana"));
        assert_eq!(most_repeated(Site::Lichess, &[one.clone(), one.clone()]), None);
        assert_eq!(most_repeated(Site::Chesscom, &[one.clone(), one]), None);
    }
}
