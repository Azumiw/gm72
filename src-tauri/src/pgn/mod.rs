//! Leitura e validação de partidas em PGN.
//!
//! O `pgn-reader` ignora em silêncio o que não reconhece (um lance "Nf9", por
//! exemplo, simplesmente desaparece). Para poder dizer ao usuário em que lance
//! está o problema, `scanner` procura antes os textos estranhos, e só depois
//! `parser` lê a partida e confere se cada lance é legal.

mod parser;
mod scanner;

pub use parser::{Game, GameSummary, PgnError, Tags, parse_game, summarize_games};
