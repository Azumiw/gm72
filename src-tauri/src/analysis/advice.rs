//! Traduz avaliações em ideias que um iniciante entende: quem está melhor e
//! quanto um lance sugerido é pior que o primeiro. Os textos ficam na interface.

use serde::Serialize;
use shakmaty::Color;

use super::{Score, math};

/// Distância dos 50% de chance de vitória em que cada nível termina. Em
/// avaliação, perto de 0,5, 1,5 e 3 peões.
const BALANCED_LIMIT: f64 = 5.0;
const SLIGHT_LIMIT: f64 = 13.0;
const CLEAR_LIMIT: f64 = 25.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Balanced,
    Slight,
    Clear,
    Winning,
    Mate,
    Checkmate,
    Draw,
}

/// Quem está melhor e quanto. `white` não importa quando há igualdade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Situation {
    pub level: Level,
    pub white: bool,
}

pub fn situation(score: Score) -> Situation {
    let advantage = math::win_percent(score) - 50.0;
    let level = match score {
        Score::Mate(_) => Level::Mate,
        Score::Checkmate { .. } => Level::Checkmate,
        Score::Draw => Level::Draw,
        Score::Cp(_) if advantage.abs() <= BALANCED_LIMIT => Level::Balanced,
        Score::Cp(_) if advantage.abs() <= SLIGHT_LIMIT => Level::Slight,
        Score::Cp(_) if advantage.abs() <= CLEAR_LIMIT => Level::Clear,
        Score::Cp(_) => Level::Winning,
    };
    Situation { level, white: advantage >= 0.0 }
}

/// Como uma sugestão do motor se compara com a primeira.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Comparison {
    /// Não há outro lance permitido.
    OnlyMove,
    Best,
    /// O melhor lance quando todos levam mate: é o que mais resiste.
    BestDefense,
    Equal,
    SlightlyWorse,
    Worse,
    /// Também dá mate, mas demora mais.
    SlowerMate,
    /// Continua ganhando, mas deixa passar um mate forçado.
    MissesMate,
    /// Leva mate, e o melhor lance evitava ou adiava isso.
    GetsMated,
}

/// `scores` vem na ordem do motor, da melhor sugestão para a pior.
pub fn compare_lines(scores: &[Score], mover: Color, legal_moves: usize) -> Vec<Comparison> {
    let Some(&best) = scores.first() else {
        return Vec::new();
    };
    let mover_mates = |score: Score| matches!(score, Score::Mate(moves) if (moves > 0) == mover.is_white());
    let mover_is_mated = |score: Score| matches!(score, Score::Mate(_)) && !mover_mates(score);

    let compare = |(rank, &score): (usize, &Score)| {
        if legal_moves == 1 {
            Comparison::OnlyMove
        } else if rank == 0 {
            if mover_is_mated(best) { Comparison::BestDefense } else { Comparison::Best }
        } else if mover_is_mated(score) {
            if score == best { Comparison::Equal } else { Comparison::GetsMated }
        } else if mover_mates(score) {
            if score == best { Comparison::Equal } else { Comparison::SlowerMate }
        } else if mover_mates(best) {
            // A fórmula de chance de vitória não distingue um mate de uma vantagem enorme.
            let situation = situation(score);
            let still_winning = situation.level == Level::Winning && situation.white == mover.is_white();
            if still_winning { Comparison::MissesMate } else { Comparison::Worse }
        } else {
            let loss = math::win_chance_loss(math::win_percent(best), math::win_percent(score), mover);
            match math::classify(false, loss) {
                math::MoveClass::Best | math::MoveClass::Excellent => Comparison::Equal,
                math::MoveClass::Good | math::MoveClass::Inaccuracy => Comparison::SlightlyWorse,
                math::MoveClass::Mistake | math::MoveClass::Blunder => Comparison::Worse,
            }
        }
    };
    scores.iter().enumerate().map(compare).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn situation_boundaries() {
        for (score, level, white) in [
            (Score::Cp(20), Level::Balanced, true),
            (Score::Cp(-50), Level::Balanced, false),
            (Score::Cp(80), Level::Slight, true),
            (Score::Cp(-200), Level::Clear, false),
            (Score::Cp(400), Level::Winning, true),
            (Score::Mate(-3), Level::Mate, false),
            (Score::Checkmate { white_wins: true }, Level::Checkmate, true),
            (Score::Draw, Level::Draw, true),
        ] {
            assert_eq!(situation(score), Situation { level, white }, "{score:?}");
        }
    }

    #[test]
    fn compares_lines_from_the_movers_side() {
        use Comparison::*;
        let compare = |scores: &[Score], mover| compare_lines(scores, mover, 30);
        let cp = Score::Cp;
        assert_eq!(
            compare(&[cp(20), cp(15), cp(-40), cp(-300)], Color::White),
            [Best, Equal, SlightlyWorse, Worse]
        );
        assert_eq!(
            compare(&[cp(-20), cp(-15), cp(40), cp(300)], Color::Black),
            [Best, Equal, SlightlyWorse, Worse]
        );
    }

    #[test]
    fn a_forced_mate_is_never_equal_to_a_mere_advantage() {
        use Comparison::*;
        let scores =
            [Score::Mate(2), Score::Mate(2), Score::Mate(5), Score::Cp(2000), Score::Cp(0), Score::Mate(-1)];
        assert_eq!(
            compare_lines(&scores, Color::White, 30),
            [Best, Equal, SlowerMate, MissesMate, Worse, GetsMated]
        );
    }

    #[test]
    fn when_mate_cannot_be_avoided_the_best_move_is_a_defense() {
        use Comparison::*;
        let scores = [Score::Mate(4), Score::Mate(4), Score::Mate(1)];
        assert_eq!(compare_lines(&scores, Color::Black, 30), [BestDefense, Equal, GetsMated]);
        assert_eq!(compare_lines(&[Score::Mate(4)], Color::Black, 1), [OnlyMove]);
    }
}
