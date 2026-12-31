//! Transforma o texto de uma partida em lances conferidos.

use std::ops::ControlFlow;

use pgn_reader::{RawTag, Reader, Skip, Visitor};
use serde::{Deserialize, Serialize};
use shakmaty::fen::Fen;
use shakmaty::san::SanPlus;
use shakmaty::{CastlingMode, Chess, Color, FromSetup, Move, Position};

use super::scanner::{self, RawGame};

/// Cabeçalhos que a interface mostra. Vazio quando o PGN não informa.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Tags {
    pub white: String,
    pub black: String,
    pub white_elo: String,
    pub black_elo: String,
    pub event: String,
    /// Onde foi jogada: um endereço no Lichess, "Chess.com" no outro.
    pub site: String,
    pub date: String,
    pub result: String,
}

/// Uma partida válida: posição inicial e lances legais da linha principal.
#[derive(Debug, Clone)]
pub struct Game {
    pub tags: Tags,
    /// `None` quando começa da posição normal do xadrez.
    pub start_fen: Option<String>,
    pub start: Chess,
    pub moves: Vec<Move>,
    /// Só esta partida, mesmo que o arquivo tivesse várias.
    pub pgn: String,
}

/// O que pode haver de errado num PGN. `code` vira uma chave de tradução.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum PgnError {
    Empty,
    NoMoves,
    InvalidFen,
    UnsupportedVariant {
        variant: String,
    },
    /// `number` e `black` dizem onde: "12. Bxh7" ou "12... Kxh7".
    UnknownText {
        number: u32,
        black: bool,
        text: String,
    },
    IllegalMove {
        number: u32,
        black: bool,
        text: String,
    },
    UnclosedComment {
        number: u32,
        black: bool,
    },
    Unreadable,
}

/// Uma linha da tela "qual destas partidas?".
#[derive(Debug, Clone, Serialize)]
pub struct GameSummary {
    pub tags: Tags,
    pub move_count: usize,
    pub pgn: String,
    pub error: Option<PgnError>,
}

/// Lista as partidas de um texto, marcando as que têm problema.
pub fn summarize_games(text: &str) -> Result<Vec<GameSummary>, PgnError> {
    let raw_games = scanner::split_games(text);
    if raw_games.is_empty() {
        return Err(PgnError::Empty);
    }
    Ok(raw_games
        .iter()
        .map(|raw| match parse_raw(raw) {
            Ok(game) => GameSummary {
                tags: game.tags,
                move_count: game.moves.len().div_ceil(2),
                pgn: game.pgn,
                error: None,
            },
            Err(Rejected { tags, error }) => {
                GameSummary { tags: *tags, move_count: 0, pgn: raw.to_pgn(), error: Some(error) }
            }
        })
        .collect())
}

/// Lê um texto com uma única partida (a primeira, se houver mais).
pub fn parse_game(pgn: &str) -> Result<Game, PgnError> {
    let raw_games = scanner::split_games(pgn);
    let raw = raw_games.first().ok_or(PgnError::Empty)?;
    parse_raw(raw).map_err(|rejected| rejected.error)
}

/// Uma partida com problema, ainda com os cabeçalhos para o usuário reconhecê-la.
struct Rejected {
    tags: Box<Tags>,
    error: PgnError,
}

fn parse_raw(raw: &RawGame) -> Result<Game, Rejected> {
    // "e.p." é um enfeite antigo da captura en passant e não muda o lance.
    let movetext = raw.movetext.replace(" e.p.", "").replace("e.p.", "");
    let cleaned = format!("{}\n{}\n", raw.tags, movetext);

    let mut collector = Collector::default();
    // O pgn-reader devolve erro, por exemplo, em cabeçalho sem aspas finais.
    let read = Reader::new(cleaned.as_bytes()).read_game(&mut collector);
    let tags = collector.tags.clone();
    let fail = |error| Err(Rejected { tags: Box::new(tags.clone()), error });

    if let Some(error) = collector.header_error {
        return fail(error);
    }
    let start = collector.start.clone().unwrap_or_default();

    // Vale o problema que aparecer primeiro na partida.
    if let Some(unknown) = scanner::find_unknown_token(&movetext)
        && unknown.plies_before <= collector.moves.len()
    {
        let (number, black) = move_position(&start, unknown.plies_before);
        return fail(if unknown.text == "{" {
            PgnError::UnclosedComment { number, black }
        } else {
            PgnError::UnknownText { number, black, text: unknown.text }
        });
    }
    if let Some(text) = collector.illegal_move {
        let (number, black) = move_position(&start, collector.moves.len());
        return fail(PgnError::IllegalMove { number, black, text });
    }
    if read.is_err() {
        return fail(PgnError::Unreadable);
    }
    if collector.moves.is_empty() {
        return fail(PgnError::NoMoves);
    }
    Ok(Game {
        tags: collector.tags,
        start_fen: collector.start_fen,
        start,
        moves: collector.moves,
        pgn: raw.to_pgn(),
    })
}

/// Número do lance e se é das pretas, depois de `plies` meios-lances.
pub fn move_position(start: &Chess, plies: usize) -> (u32, bool) {
    let black_offset = usize::from(start.turn() == Color::Black);
    let total = plies + black_offset;
    let number = start.fullmoves().get() + (total / 2) as u32;
    (number, total % 2 == 1)
}

/// Recebe os pedaços da partida conforme o `pgn-reader` avança.
#[derive(Default)]
struct Collector {
    tags: Tags,
    start_fen: Option<String>,
    start: Option<Chess>,
    position: Chess,
    moves: Vec<Move>,
    header_error: Option<PgnError>,
    illegal_move: Option<String>,
}

impl Collector {
    fn read_fen(&mut self, value: &str) {
        // Programas antigos deixam direitos de roque ou en passant impossíveis;
        // isso não impede de jogar a partida, então é apenas corrigido.
        let parsed = value.parse::<Fen>().ok().and_then(|fen| {
            match Chess::from_setup(fen.into_setup(), CastlingMode::Standard) {
                Ok(position) => Some(position),
                Err(error) => match error.ignore_invalid_castling_rights() {
                    Ok(position) => Some(position),
                    Err(error) => error.ignore_invalid_ep_square().ok(),
                },
            }
        });
        match parsed {
            Some(position) if position != Chess::default() => {
                self.start_fen = Some(crate::analysis::fen_of(&position));
                self.start = Some(position);
            }
            Some(_) => {}
            None => self.header_error = Some(PgnError::InvalidFen),
        }
    }
}

impl Visitor for Collector {
    type Tags = ();
    type Movetext = ();
    type Output = ();

    fn begin_tags(&mut self) -> ControlFlow<(), ()> {
        ControlFlow::Continue(())
    }

    fn tag(&mut self, _: &mut (), name: &[u8], value: RawTag<'_>) -> ControlFlow<()> {
        let value = value.decode_utf8_lossy().trim().to_owned();
        // "?" é como o PGN escreve "desconhecido".
        let known = if value.chars().all(|c| "?.*-".contains(c)) { String::new() } else { value.clone() };
        match name {
            b"White" => self.tags.white = known,
            b"Black" => self.tags.black = known,
            b"WhiteElo" => self.tags.white_elo = known,
            b"BlackElo" => self.tags.black_elo = known,
            b"Event" => self.tags.event = known,
            b"Site" => self.tags.site = known,
            b"Date" => self.tags.date = known,
            b"Result" => self.tags.result = value,
            b"FEN" => self.read_fen(&value),
            b"Variant" => {
                let normalized = value.to_lowercase();
                let supported = ["", "standard", "chess", "from position", "normal"];
                if !supported.contains(&normalized.as_str()) {
                    self.header_error = Some(PgnError::UnsupportedVariant { variant: value });
                }
            }
            _ => {}
        }
        ControlFlow::Continue(())
    }

    fn begin_movetext(&mut self, _: ()) -> ControlFlow<(), ()> {
        if self.header_error.is_some() {
            return ControlFlow::Break(());
        }
        self.position = self.start.clone().unwrap_or_default();
        ControlFlow::Continue(())
    }

    fn san(&mut self, _: &mut (), san_plus: SanPlus) -> ControlFlow<()> {
        match san_plus.san.to_move(&self.position) {
            Ok(legal_move) => {
                self.position.play_unchecked(legal_move);
                self.moves.push(legal_move);
                ControlFlow::Continue(())
            }
            Err(_) => {
                self.illegal_move = Some(san_plus.to_string());
                ControlFlow::Break(())
            }
        }
    }

    fn begin_variation(&mut self, _: &mut ()) -> ControlFlow<(), Skip> {
        // Só a linha principal é analisada.
        ControlFlow::Continue(Skip(true))
    }

    fn outcome(&mut self, _: &mut (), outcome: pgn_reader::Outcome) -> ControlFlow<()> {
        if self.tags.result.is_empty() {
            self.tags.result = outcome.to_string();
        }
        ControlFlow::Continue(())
    }

    fn end_game(&mut self, _: ()) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPERA: &str = include_str!("../../../exemplos/partida-da-opera.pgn");

    #[test]
    fn reads_the_opera_game() {
        let game = parse_game(OPERA).unwrap();
        assert_eq!(game.moves.len(), 33);
        assert_eq!(game.tags.white, "Paul Morphy");
        assert_eq!(game.tags.result, "1-0");
        assert!(game.start_fen.is_none());
        let mut position = game.start.clone();
        game.moves.iter().for_each(|m| position.play_unchecked(*m));
        assert!(position.is_checkmate());
    }

    #[test]
    fn ignores_comments_variations_and_symbols() {
        let game = parse_game(
            "1.e4! {melhor (que d4)} e5 $1 (1... c5 2. Nf3 (2. c3 d5) d6) 2. Nf3 ; fim de linha Nf9\nNc6 3. Bb5 +- a6 1/2-1/2",
        )
        .unwrap();
        assert_eq!(game.moves.len(), 6);
        assert_eq!(game.tags.result, "1/2-1/2");
    }

    #[test]
    fn accepts_blank_lines_windows_line_endings_and_zero_castling() {
        let game =
            parse_game("\u{feff}[White \"A\"]\r\n\r\n1. e4 e5\r\n\r\n2. Nf3 Nc6 3. Bc4 Bc5 4. 0-0 Nf6 *\r\n")
                .unwrap();
        assert_eq!(game.moves.len(), 8);
        assert_eq!(game.tags.white, "A");
    }

    #[test]
    fn accepts_en_passant_suffix() {
        let game = parse_game("1. e4 a6 2. e5 d5 3. exd6e.p. *").unwrap();
        assert_eq!(game.moves.len(), 5);
    }

    #[test]
    fn starts_from_fen_with_black_to_move() {
        let game =
            parse_game("[FEN \"4k3/8/8/8/8/8/4P3/4K3 b - - 0 30\"]\n[SetUp \"1\"]\n\n30... Kd7 31. e4 *")
                .unwrap();
        assert_eq!(game.moves.len(), 2);
        assert!(game.start_fen.is_some());
        assert_eq!(move_position(&game.start, 0), (30, true));
        assert_eq!(move_position(&game.start, 1), (31, false));
    }

    #[test]
    fn splits_several_games() {
        let text = format!("{OPERA}\n\n[White \"X\"]\n[Black \"Y\"]\n\n1. d4 d5 1/2-1/2\n");
        let games = summarize_games(&text).unwrap();
        assert_eq!(games.len(), 2);
        assert_eq!(games[1].tags.white, "X");
        assert_eq!(games[1].move_count, 1);
        assert_eq!(parse_game(&games[1].pgn).unwrap().moves.len(), 2);

        let without_tags = summarize_games("1. e4 e5 1-0\n1. d4 d5 0-1").unwrap();
        assert_eq!(without_tags.len(), 2);
    }

    #[test]
    fn illegal_move_tells_where() {
        assert_eq!(
            parse_game("1. e4 e5 2. Nf3 Nc6 3. Bb6 a6").unwrap_err(),
            PgnError::IllegalMove { number: 3, black: false, text: "Bb6".into() }
        );
        assert_eq!(
            parse_game("1. e4 Ke6").unwrap_err(),
            PgnError::IllegalMove { number: 1, black: true, text: "Ke6".into() }
        );
    }

    #[test]
    fn unknown_text_tells_where() {
        assert_eq!(
            parse_game("1. e4 e5 2. Nf9 Nc6").unwrap_err(),
            PgnError::UnknownText { number: 2, black: false, text: "Nf9".into() }
        );
        assert_eq!(
            parse_game("isto não é xadrez").unwrap_err(),
            PgnError::UnknownText { number: 1, black: false, text: "isto".into() }
        );
    }

    #[test]
    fn other_invalid_inputs() {
        assert_eq!(parse_game("  \n ").unwrap_err(), PgnError::Empty);
        assert_eq!(parse_game("[White \"A\"]\n\n*").unwrap_err(), PgnError::NoMoves);
        assert_eq!(parse_game("[FEN \"nada disso\"]\n\n1. e4").unwrap_err(), PgnError::InvalidFen);
        assert_eq!(
            parse_game("[Variant \"Atomic\"]\n\n1. e4").unwrap_err(),
            PgnError::UnsupportedVariant { variant: "Atomic".into() }
        );
        assert_eq!(
            parse_game("1. e4 {sem fim").unwrap_err(),
            PgnError::UnclosedComment { number: 1, black: true }
        );
    }

    #[test]
    fn strange_inputs_never_panic() {
        for text in ["}", ")))", "((((", "{", "½", "1.", "[", "[White \"", "…", "é\u{301}", "$", "1. e4 }"]
        {
            let _ = summarize_games(text);
        }
    }
}
