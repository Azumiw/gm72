//! Fórmulas de chance de vitória, classificação e precisão.
//!
//! Seguem o Lichess: `scalachess/core/src/main/scala/eval.scala` e
//! `lila/modules/analyse/src/main/AccuracyPercent.scala`.

use serde::Serialize;
use shakmaty::Color;

use super::Score;

/// Avaliação que o Lichess atribui à posição inicial normal.
pub const INITIAL_POSITION_CP: i32 = 15;
/// Acima disso a vantagem já é decisiva; mate conta como este valor.
const CP_LIMIT: i32 = 1000;

/// Chance de vitória das brancas, de 0 a 100.
pub fn win_percent(score: Score) -> f64 {
    match score {
        Score::Cp(cp) => win_percent_from_cp(cp),
        Score::Mate(moves) => win_percent_from_cp(if moves > 0 { CP_LIMIT } else { -CP_LIMIT }),
        Score::Checkmate { white_wins: true } => 100.0,
        Score::Checkmate { white_wins: false } => 0.0,
        Score::Draw => 50.0,
    }
}

pub fn win_percent_from_cp(cp: i32) -> f64 {
    let cp = f64::from(cp.clamp(-CP_LIMIT, CP_LIMIT));
    50.0 + 50.0 * (2.0 / (1.0 + (-0.00368208 * cp).exp()) - 1.0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveClass {
    Best,
    Excellent,
    Good,
    Inaccuracy,
    Mistake,
    Blunder,
}

/// Quanto quem jogou perdeu de chance de vitória, de 0 a 1.
pub fn win_chance_loss(white_before: f64, white_after: f64, mover: Color) -> f64 {
    let drop = match mover {
        Color::White => white_before - white_after,
        Color::Black => white_after - white_before,
    };
    (drop / 100.0).max(0.0)
}

pub fn classify(is_engine_first_choice: bool, loss: f64) -> MoveClass {
    // Evita que 0,05 calculado como 0,05000000000000001 caia na classe seguinte.
    const ROUNDING: f64 = 1e-9;
    let within = |limit: f64| loss <= limit + ROUNDING;
    if is_engine_first_choice {
        MoveClass::Best
    } else if within(0.02) {
        MoveClass::Excellent
    } else if within(0.05) {
        MoveClass::Good
    } else if within(0.10) {
        MoveClass::Inaccuracy
    } else if within(0.20) {
        MoveClass::Mistake
    } else {
        MoveClass::Blunder
    }
}

/// Precisão de um lance, de 0 a 100, pela queda de chance de vitória (0 a 100).
pub fn move_accuracy(drop: f64) -> f64 {
    if drop <= 0.0 {
        return 100.0;
    }
    let raw = 103.1668100711649 * (-0.04354415386753951 * drop).exp() - 3.166924740191411;
    // O +1 é o bônus do Lichess pela imperfeição da análise.
    (raw + 1.0).clamp(0.0, 100.0)
}

/// Precisão de cada cor. `None` quando a cor não jogou nenhum lance.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Accuracies {
    pub white: Option<f64>,
    pub black: Option<f64>,
}

/// Precisão de um trecho da partida.
///
/// `white_win_percents` tem uma posição a mais que o número de lances: a
/// posição antes do primeiro lance e a posição depois de cada um.
pub fn game_accuracy(white_win_percents: &[f64], first_mover: Color) -> Accuracies {
    let weights = volatility_weights(white_win_percents);
    let mut white = Vec::new();
    let mut black = Vec::new();

    for (index, (pair, weight)) in white_win_percents.windows(2).zip(weights).enumerate() {
        let mover = if index % 2 == 0 { first_mover } else { !first_mover };
        let accuracy = move_accuracy(win_chance_loss(pair[0], pair[1], mover) * 100.0);
        match mover {
            Color::White => white.push((accuracy, weight)),
            Color::Black => black.push((accuracy, weight)),
        }
    }
    Accuracies { white: combine(&white), black: combine(&black) }
}

/// Um peso por lance: trechos agitados da partida contam mais que os calmos.
fn volatility_weights(win_percents: &[f64]) -> Vec<f64> {
    let window_size = (win_percents.len().saturating_sub(1) / 10).clamp(2, 8);
    if win_percents.len() < window_size {
        return Vec::new();
    }
    let first_window = &win_percents[..window_size];
    // As repetições iniciais fazem haver uma janela para cada lance.
    std::iter::repeat_n(first_window, window_size - 2)
        .chain(win_percents.windows(window_size))
        .map(|window| standard_deviation(window).clamp(0.5, 12.0))
        .collect()
}

fn standard_deviation(values: &[f64]) -> f64 {
    let count = values.len() as f64;
    let mean = values.iter().sum::<f64>() / count;
    (values.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / count).sqrt()
}

/// Média entre a média ponderada e a média harmônica.
fn combine(accuracies_and_weights: &[(f64, f64)]) -> Option<f64> {
    if accuracies_and_weights.is_empty() {
        return None;
    }
    let total_weight: f64 = accuracies_and_weights.iter().map(|(_, weight)| weight).sum();
    let weighted =
        accuracies_and_weights.iter().map(|(accuracy, weight)| accuracy * weight).sum::<f64>() / total_weight;
    // O Lichess usa no mínimo 1 aqui: um único lance de precisão 0 dividiria por zero.
    let harmonic = accuracies_and_weights.len() as f64
        / accuracies_and_weights.iter().map(|(accuracy, _)| 1.0 / accuracy.max(1.0)).sum::<f64>();
    Some((weighted + harmonic) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        assert!((actual - expected).abs() <= tolerance, "{actual} não é próximo de {expected}");
    }

    #[test]
    fn win_percent_reference_values() {
        assert_close(win_percent(Score::Cp(0)), 50.0, 1e-9);
        assert_close(win_percent(Score::Cp(100)), 59.1, 0.05);
        assert_close(win_percent(Score::Cp(-100)), 40.9, 0.05);
        assert_eq!(win_percent(Score::Cp(5000)), win_percent(Score::Cp(1000)));
        assert_eq!(win_percent(Score::Mate(3)), win_percent(Score::Cp(1000)));
        assert_eq!(win_percent(Score::Mate(-3)), win_percent(Score::Cp(-1000)));
        assert_eq!(win_percent(Score::Checkmate { white_wins: true }), 100.0);
        assert_eq!(win_percent(Score::Checkmate { white_wins: false }), 0.0);
        assert_eq!(win_percent(Score::Draw), 50.0);
    }

    #[test]
    fn engine_score_changes_sign_for_black() {
        assert_eq!(Score::Cp(30).for_white(Color::Black), Score::Cp(-30));
        assert_eq!(Score::Cp(30).for_white(Color::White), Score::Cp(30));
        assert_eq!(Score::Mate(-2).for_white(Color::Black), Score::Mate(2));
    }

    #[test]
    fn move_accuracy_reference_values() {
        assert_eq!(move_accuracy(0.0), 100.0);
        assert_eq!(move_accuracy(-5.0), 100.0);
        assert_close(move_accuracy(10.0), 64.6, 0.05);
        assert_eq!(move_accuracy(100.0), 0.0);
    }

    #[test]
    fn class_boundaries() {
        assert_eq!(classify(true, 0.5), MoveClass::Best);
        for (loss, expected) in [
            (0.0, MoveClass::Excellent),
            (0.02, MoveClass::Excellent),
            (0.0201, MoveClass::Good),
            (0.05, MoveClass::Good),
            (0.0501, MoveClass::Inaccuracy),
            (0.10, MoveClass::Inaccuracy),
            (0.1001, MoveClass::Mistake),
            (0.20, MoveClass::Mistake),
            (0.2001, MoveClass::Blunder),
            (1.0, MoveClass::Blunder),
        ] {
            assert_eq!(classify(false, loss), expected, "perda {loss}");
        }
    }

    #[test]
    fn loss_is_from_the_movers_side() {
        assert_close(win_chance_loss(60.0, 50.0, Color::White), 0.1, 1e-9);
        assert_eq!(win_chance_loss(60.0, 50.0, Color::Black), 0.0);
        assert_close(win_chance_loss(40.0, 65.0, Color::Black), 0.25, 1e-9);
    }

    #[test]
    fn accuracy_of_very_short_games() {
        assert_eq!(game_accuracy(&[50.0], Color::White), Accuracies { white: None, black: None });
        assert_eq!(game_accuracy(&[], Color::White), Accuracies { white: None, black: None });

        let one_move = game_accuracy(&[50.0, 40.0], Color::White);
        assert_close(one_move.white.unwrap(), 64.6, 0.05);
        assert_eq!(one_move.black, None);

        // Mate do louco: brancas erram, pretas jogam com perfeição.
        let short = game_accuracy(&[51.4, 45.0, 45.0, 2.5, 0.0], Color::White);
        assert_eq!(short.black, Some(100.0));
        assert!(short.white.unwrap() < 60.0);
    }

    #[test]
    fn accuracy_when_black_moves_first() {
        let result = game_accuracy(&[50.0, 70.0, 70.0], Color::Black);
        assert_eq!(result.white, Some(100.0));
        assert!(result.black.unwrap() < 50.0);
    }

    #[test]
    fn accuracy_matches_a_hand_calculation() {
        // Janela 2; pesos: 5 (50→40), 0,5 (40→40), 10 (40→20).
        let result = game_accuracy(&[50.0, 40.0, 40.0, 20.0], Color::White);
        let (first, second) = (move_accuracy(10.0), move_accuracy(20.0));
        let weighted = (first * 5.0 + second * 10.0) / 15.0;
        let harmonic = 2.0 / (1.0 / first + 1.0 / second);
        assert_close(result.white.unwrap(), (weighted + harmonic) / 2.0, 1e-9);
        assert_eq!(result.black, Some(100.0));
    }

    #[test]
    fn there_is_one_weight_per_move() {
        for positions in 2..200 {
            let values = vec![50.0; positions];
            assert_eq!(volatility_weights(&values).len(), positions - 1);
        }
    }
}
