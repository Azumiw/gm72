//! O adversário do Treinador: responde como jogadores de verdade respondem.
//! Fora do material não há estatística, e quem escolhe os lances é o Stockfish.

use std::hash::{BuildHasher, RandomState};

use serde::Deserialize;
use shakmaty::Color;

use super::material::{Opening, Side};
use super::study::{ChoiceView, Verdict, study};
use crate::analysis::{self, PositionEvaluation};

/// Fora do material, o treino para quando a partida chega ao tamanho das aulas:
/// 7 lances de cada lado. O adversário não joga o último, para quem treina fechar a linha.
const LAST_REPLY_PLY: usize = 13;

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
    pick(&next, level, roll()).map(|choice| choice.played.uci.clone())
}

/// Um número de 0 a 1. É só para variar o treino: o acaso da biblioteca padrão basta.
fn roll() -> f64 {
    RandomState::new().hash_one(0) as f64 / u64::MAX as f64
}

/// Depois de `ply` lances fora do material, o adversário ainda responde?
pub fn replies_outside(ply: usize) -> bool {
    ply < LAST_REPLY_PLY
}

/// Sorteia entre as sugestões do motor. O iniciante também joga as um pouco piores.
/// `None` se a partida acabou.
pub fn reply_outside(evaluation: &PositionEvaluation, mover: Color, level: Level) -> Option<String> {
    pick_outside(evaluation, mover, level, roll())
}

fn pick_outside(evaluation: &PositionEvaluation, mover: Color, level: Level, roll: f64) -> Option<String> {
    let best = evaluation.lines.first()?.score;
    let plausible: Vec<_> = evaluation
        .lines
        .iter()
        .filter(|line| match Verdict::from_loss(analysis::loss(best, line.score, mover)) {
            Verdict::Good => true,
            Verdict::Inaccuracy => level == Level::Beginner,
            _ => false,
        })
        .collect();
    let index = (roll * plausible.len() as f64) as usize;
    plausible.get(index.min(plausible.len() - 1))?.moves.first().cloned()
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
    use crate::analysis::{EngineLine, Score};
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

    #[test]
    fn outside_the_material_only_plausible_moves_are_drawn() {
        let line = |cp, uci: &str| EngineLine { score: Score::Cp(cp), moves: vec![uci.into()] };
        // Pretas jogam: quanto maior a nota, pior para elas.
        let lines = vec![line(0, "a7a6"), line(70, "b7b6"), line(400, "c7c6")];
        let evaluation = PositionEvaluation { score: Score::Cp(0), depth: 9, lines };
        let draw = |level, roll| pick_outside(&evaluation, Color::Black, level, roll).unwrap();
        assert_eq!((draw(Level::Beginner, 0.0), draw(Level::Beginner, 1.0)), ("a7a6".into(), "b7b6".into()));
        assert_eq!(draw(Level::Intermediate, 1.0), "a7a6");
        let over = PositionEvaluation { score: Score::Draw, depth: 0, lines: Vec::new() };
        assert_eq!(pick_outside(&over, Color::Black, Level::Beginner, 0.5), None);
        assert!(replies_outside(12) && !replies_outside(13));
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
