//! Interpreta as linhas "info" do protocolo UCI.

use shakmaty::Color;

use crate::analysis::{EngineLine, PositionEvaluation, Score};

/// A continuação completa pode passar de 30 lances; a tela usa bem menos.
const MAX_LINE_MOVES: usize = 12;

#[derive(Debug, Clone, PartialEq)]
struct InfoLine {
    rank: usize,
    depth: u32,
    /// Ponto de vista de quem joga, como o UCI informa.
    score: Score,
    /// O motor ainda não tinha certeza do valor ("lowerbound"/"upperbound").
    is_bound: bool,
    moves: Vec<String>,
}

fn parse_info(line: &str) -> Option<InfoLine> {
    let mut words = line.strip_prefix("info ")?.split_whitespace();
    let mut info = InfoLine { rank: 1, depth: 0, score: Score::Cp(0), is_bound: false, moves: Vec::new() };
    let mut has_score = false;
    while let Some(word) = words.next() {
        match word {
            // Texto livre: nada depois daqui é dado.
            "string" => return None,
            "depth" => info.depth = words.next()?.parse().ok()?,
            "multipv" => info.rank = words.next()?.parse().ok()?,
            "score" => {
                let kind = words.next()?;
                let value = words.next()?.parse().ok()?;
                info.score = if kind == "mate" { Score::Mate(value) } else { Score::Cp(value) };
                has_score = true;
            }
            "lowerbound" | "upperbound" => info.is_bound = true,
            "pv" => info.moves = words.by_ref().take(MAX_LINE_MOVES).map(str::to_owned).collect(),
            _ => {}
        }
    }
    (has_score && !info.moves.is_empty() && info.rank >= 1).then_some(info)
}

/// Reúne as melhores linhas de uma busca.
///
/// O motor manda as linhas em rodadas, sempre a partir da 1ª. Só linhas da mesma
/// rodada combinam entre si: misturar rodadas faria um lance aparecer duas vezes.
#[derive(Debug, Default)]
pub struct SearchCollector {
    current: Vec<InfoLine>,
    /// A última rodada completa antes da atual.
    previous: Vec<InfoLine>,
}

impl SearchCollector {
    pub fn read(&mut self, line: &str) {
        let Some(info) = parse_info(line) else { return };
        if info.rank == 1 {
            let finished = std::mem::take(&mut self.current);
            if finished.len() >= self.previous.len() {
                self.previous = finished;
            }
        }
        if info.rank == self.current.len() + 1 {
            self.current.push(info);
        }
    }

    /// Resultado final, já do ponto de vista das brancas.
    pub fn finish(self, turn: Color) -> Option<PositionEvaluation> {
        let Self { current, previous } = self;
        let mut found = if current.len() >= previous.len() {
            current.into_iter().map(|info| Self::prefer_certain(info, &previous)).collect()
        } else {
            previous
        };
        // Quando a busca para no meio, a 2ª e a 3ª linhas podem ter sido vistas
        // com profundidades diferentes e ficar fora de ordem. A 1ª é sempre a escolhida.
        if let Some(alternatives) = found.get_mut(1..) {
            alternatives.sort_by_key(|info| std::cmp::Reverse(ranking(info.score)));
        }
        let best = found.first()?;
        Some(PositionEvaluation {
            score: best.score.for_white(turn),
            depth: best.depth,
            lines: found
                .iter()
                .map(|info| EngineLine { score: info.score.for_white(turn), moves: info.moves.clone() })
                .collect(),
        })
    }

    /// Troca um valor incerto pelo valor certo do mesmo lance na rodada anterior, se houver.
    fn prefer_certain(info: InfoLine, previous: &[InfoLine]) -> InfoLine {
        let same_move = |other: &&InfoLine| !other.is_bound && other.moves[0] == info.moves[0];
        match previous.iter().find(same_move) {
            Some(certain) if info.is_bound => certain.clone(),
            _ => info,
        }
    }
}

/// Quanto maior, melhor para quem joga. Mate rápido vale mais que mate lento.
fn ranking(score: Score) -> i32 {
    const MATE: i32 = 1_000_000;
    match score {
        Score::Mate(moves) if moves > 0 => MATE - moves,
        Score::Mate(moves) => -MATE - moves,
        Score::Cp(cp) => cp,
        // O motor só informa centipeões ou mate.
        Score::Checkmate { .. } | Score::Draw => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_latest_line_of_each_rank() {
        let mut collector = SearchCollector::default();
        for line in [
            "info string NNUE evaluation using nn.nnue",
            "info depth 1 seldepth 2 multipv 1 score cp 10 nodes 20 nps 100 pv e2e4",
            "info depth 1 seldepth 2 multipv 2 score cp 5 nodes 20 nps 100 pv d2d4",
            "info depth 2 seldepth 2 multipv 1 score cp 30 nodes 40 pv d2d4 d7d5",
            "info depth 2 multipv 2 score mate -3 nodes 40 pv g2g4 e7e5",
            "info depth 3 multipv 1 score cp 99 lowerbound nodes 50 pv a2a3",
            "info depth 3 currmove e2e4 currmovenumber 1",
        ] {
            collector.read(line);
        }
        let result = collector.finish(Color::Black).unwrap();
        assert_eq!(result.score, Score::Cp(-30));
        assert_eq!(result.depth, 2);
        assert_eq!(result.lines[0].moves, ["d2d4", "d7d5"]);
        assert_eq!(result.lines[1].score, Score::Mate(3));
    }

    #[test]
    fn alternatives_are_sorted_for_the_side_to_move() {
        let mut collector = SearchCollector::default();
        for (rank, score) in [(1, "cp 10"), (2, "mate -5"), (3, "cp 5"), (4, "mate -2"), (5, "mate 3")] {
            collector.read(&format!("info depth 9 multipv {rank} score {score} pv e2e4"));
        }
        let scores: Vec<_> =
            collector.finish(Color::White).unwrap().lines.iter().map(|line| line.score).collect();
        assert_eq!(scores, [Score::Cp(10), Score::Mate(3), Score::Cp(5), Score::Mate(-5), Score::Mate(-2)]);
    }

    /// Saída real do Stockfish 19: a 3ª linha da última rodada veio incerta.
    #[test]
    fn never_mixes_lines_of_different_rounds() {
        let mut collector = SearchCollector::default();
        for line in [
            "info depth 10 multipv 1 score cp -43 nodes 213622 pv e5d4",
            "info depth 10 multipv 2 score cp -45 nodes 213622 pv g8f6",
            "info depth 10 multipv 3 score cp -54 nodes 213622 pv b8d7",
            "info depth 10 multipv 1 score cp -43 nodes 300714 pv g8f6",
            "info depth 10 multipv 2 score cp -49 nodes 300714 pv b8d7",
            "info depth 10 multipv 3 score cp -68 upperbound nodes 300714 pv e5d4",
        ] {
            collector.read(line);
        }
        let lines = collector.finish(Color::White).unwrap().lines;
        let found: Vec<_> = lines.iter().map(|line| (line.moves[0].as_str(), line.score)).collect();
        // O valor incerto de e5d4 dá lugar ao último valor certo do mesmo lance.
        assert_eq!(found, [("g8f6", Score::Cp(-43)), ("e5d4", Score::Cp(-43)), ("b8d7", Score::Cp(-49))]);
    }

    #[test]
    fn nothing_useful_gives_no_result() {
        let mut collector = SearchCollector::default();
        collector.read("info depth");
        collector.read("info depth 0 score mate 0");
        collector.read("qualquer coisa");
        assert!(collector.finish(Color::White).is_none());
    }
}
