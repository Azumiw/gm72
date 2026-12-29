//! O adversário do Treinador: responde como jogadores de verdade respondem.

use std::hash::{BuildHasher, RandomState};

use serde::Deserialize;

use super::material::{Opening, Side};
use super::study::{ChoiceView, study};

/// Muda só a frequência das respostas do adversário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// Partidas abaixo de 1200.
    Beginner,
    /// Partidas de 1400 a 2000.
    Intermediate,
}

impl Level {
    /// Como é guardado no progresso.
    pub fn name(self) -> &'static str {
        match self {
            Level::Beginner => "beginner",
            Level::Intermediate => "intermediate",
        }
    }
}

/// Sorteia a resposta do adversário depois de `moves`, em UCI.
/// `None` quando a linha acabou, é a vez da pessoa ou os lances são impossíveis.
pub fn reply(opening: &Opening, side: Side, moves: &[String], level: Level) -> Option<String> {
    let next = study(opening, side, moves)?.next;
    if next.first()?.mine {
        return None;
    }
    // O sorteio é só para variar o treino: o acaso da biblioteca padrão basta.
    let roll = RandomState::new().hash_one(moves) as f64 / u64::MAX as f64;
    pick(&next, level, roll).map(|choice| choice.played.uci.clone())
}

/// `roll` vai de 0 a 1. Cada lance ocupa um pedaço do tamanho da sua frequência.
fn pick(choices: &[ChoiceView], level: Level, roll: f64) -> Option<&ChoiceView> {
    let weight = |choice: &ChoiceView| match level {
        Level::Beginner => choice.beginners,
        Level::Intermediate => choice.club,
    };
    let total: f64 = choices.iter().map(weight).sum();
    let mut left = roll * total;
    choices
        .iter()
        .find(|choice| {
            left -= weight(choice);
            left < 0.0
        })
        // Ninguém deste nível chegou aqui, ou sobrou um resto de arredondamento.
        .or(choices.first())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::openings::openings;

    #[test]
    fn frequent_moves_are_drawn_more_often() {
        let opening = &openings()[0];
        let next = study(opening, Side::Black, &opening.start).unwrap().next;
        let share = |level, wanted: &str| {
            let hits = (0..1000)
                .filter(|step| pick(&next, level, *step as f64 / 1000.0).unwrap().played.uci == wanted);
            hits.count() as f64 / 1000.0
        };
        let taken = next.iter().find(|choice| choice.played.uci == "e4d5").unwrap();
        let (beginners, club): (f64, f64) =
            next.iter().fold((0.0, 0.0), |sum, choice| (sum.0 + choice.beginners, sum.1 + choice.club));
        assert!((share(Level::Beginner, "e4d5") - taken.beginners / beginners).abs() < 0.01);
        assert!((share(Level::Intermediate, "e4d5") - taken.club / club).abs() < 0.01);
        assert!(share(Level::Beginner, "e4d5") < share(Level::Intermediate, "e4d5"));
    }

    /// Joga muitos treinos seguindo a aula: todos precisam chegar a um fim.
    #[test]
    fn every_training_reaches_the_end_of_a_line() {
        let opening = &openings()[0];
        for side in [Side::White, Side::Black] {
            for level in [Level::Beginner, Level::Intermediate] {
                let mut lengths = Vec::new();
                for _ in 0..100 {
                    let mut moves = opening.start.clone();
                    let mut mine = 0;
                    loop {
                        let view = study(opening, side, &moves).unwrap();
                        let Some(first) = view.next.first() else { break };
                        if first.mine {
                            mine += 1;
                            moves.push(first.played.uci.clone());
                        } else {
                            moves.push(reply(opening, side, &moves, level).unwrap());
                        }
                    }
                    assert!(moves.len() < 40);
                    lengths.push(mine);
                }
                lengths.sort_unstable();
                println!("{side:?} {level:?}: {} a {}, mediana {}", lengths[0], lengths[99], lengths[50]);
                assert!(lengths[0] >= 1);
            }
        }
    }
}
