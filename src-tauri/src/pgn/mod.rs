//! Leitura e validação de partidas em PGN.
//!
//! O `pgn-reader` ignora em silêncio o que não reconhece (um lance "Nf9", por
//! exemplo, simplesmente desaparece). Para poder dizer ao usuário em que lance
//! está o problema, `scanner` procura antes os textos estranhos, e só depois
//! `parser` lê a partida e confere se cada lance é legal.

mod parser;
mod scanner;

pub use parser::{Game, GameSummary, PgnError, Tags, parse_game, summarize_games};

/// Um campo de um PGN já guardado, sem ler a partida inteira.
pub fn tag_in<'a>(pgn: &'a str, name: &str) -> &'a str {
    pgn.lines()
        .map(str::trim)
        .take_while(|line| line.is_empty() || line.starts_with('['))
        .find_map(|line| {
            line.strip_prefix('[')?.strip_prefix(name)?.trim_start().strip_prefix('"')?.strip_suffix("\"]")
        })
        .unwrap_or_default()
        .trim_matches(|c: char| "?.*- ".contains(c))
}
