//! O tipo de um erro, provado só com o que o histórico já guarda.
//!
//! Compara a avaliação de antes e de depois do lance e joga as linhas salvas. Não
//! chama o Stockfish. Muitos erros não têm explicação simples, e isso é normal:
//! é melhor não dizer nada do que inventar um motivo.

use serde::{Deserialize, Serialize};
use shakmaty::uci::UciMove;
use shakmaty::{Chess, Color, Move, Position, Role};

use crate::analysis::{self, PositionEvaluation, Score};

/// Da chance de vitória, de 0 a 1: um "Erro" ou uma "Capivarada".
const MIN_LOSS: f64 = 0.1;
/// Em pontos de peças: menos que isto não é ganhar nem perder uma peça.
const MIN_GAIN: i32 = 2;
/// Mates mais longos que isto não dá para cobrar de quem está aprendendo.
const SHORT_MATE: i32 = 3;

/// Do mais claro ao menos claro. Um erro recebe o primeiro que servir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    AllowedMate,
    MissedMate,
    HungPiece,
    MissedCapture,
    LostSequence,
    /// Fica fora do resumo: ver `is_reliable`.
    MissedSequence,
}

impl Kind {
    /// Conferido à mão em partidas reais, "não viu a sequência" errou mais de 1 em cada
    /// 10: a linha salva às vezes acaba no meio de uma troca, e o ganho não existe.
    pub fn is_reliable(self) -> bool {
        self != Self::MissedSequence
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mistake {
    /// `None` é um erro sem explicação.
    pub kind: Option<Kind>,
    /// Quanta chance de vitória o lance custou, de 0 a 1.
    pub loss: f64,
}

/// A linha salva tem um lance que não dá para jogar.
#[derive(Debug, PartialEq, Eq)]
pub struct BrokenLine;

/// O que o lance custou, ou `None` se ele não foi um erro.
pub fn mistake(
    before: &Chess,
    played: Move,
    best: &PositionEvaluation,
    reply: &PositionEvaluation,
) -> Result<Option<Mistake>, BrokenLine> {
    let loss = analysis::loss(best.score, reply.score, before.turn());
    if loss < MIN_LOSS {
        return Ok(None);
    }
    Ok(Some(Mistake { kind: kind_of(before, played, best, reply)?, loss }))
}

fn kind_of(
    before: &Chess,
    played: Move,
    best: &PositionEvaluation,
    reply: &PositionEvaluation,
) -> Result<Option<Kind>, BrokenLine> {
    let me = before.turn();
    // Positivo quando o mate é a favor da pessoa.
    let mate = |score: Score| match score {
        Score::Mate(moves) => Some(if me == Color::White { moves } else { -moves }),
        _ => None,
    };
    let (had, got) = (mate(best.score), mate(reply.score));
    if got.is_some_and(|moves| (-SHORT_MATE..0).contains(&moves)) && had.is_none_or(|moves| moves > 0) {
        return Ok(Some(Kind::AllowedMate));
    }
    if had.is_some_and(|moves| (1..=SHORT_MATE).contains(&moves)) && got.is_none_or(|moves| moves < 0) {
        return Ok(Some(Kind::MissedMate));
    }

    let mut after = before.clone();
    after.play_unchecked(played);
    let start = material(before, me);
    let mut lost = 0;
    // Sem linha, a partida acabou neste lance.
    if let Some(line) = reply.lines.first() {
        let line = read(&after, &line.moves)?;
        lost = start - material_after(&after, &line, me);
        // Trocar bispo por bispo não é perder uma peça.
        let already_won = played.capture().map_or(0, value);
        if let Some(&answer) = line.first()
            && captures_a_piece(answer)
            && exchange(&after, answer) - already_won >= MIN_GAIN
            && lost >= MIN_GAIN
        {
            return Ok(Some(Kind::HungPiece));
        }
    }

    let line = best.lines.first().ok_or(BrokenLine)?;
    let line = read(before, &line.moves)?;
    let won = material_after(before, &line, me) - start;
    let took_well = played.is_capture() && exchange(before, played) >= MIN_GAIN;
    if let Some(&better) = line.first()
        && captures_a_piece(better)
        && exchange(before, better) >= MIN_GAIN
        && won >= MIN_GAIN
        && !took_well
    {
        return Ok(Some(Kind::MissedCapture));
    }
    Ok(if lost >= MIN_GAIN {
        Some(Kind::LostSequence)
    } else if won >= MIN_GAIN {
        Some(Kind::MissedSequence)
    } else {
        None
    })
}

fn value(role: Role) -> i32 {
    match role {
        Role::Pawn => 1,
        Role::Knight | Role::Bishop => 3,
        Role::Rook => 5,
        Role::Queen => 9,
        Role::King => 0,
    }
}

fn captures_a_piece(played: Move) -> bool {
    played.capture().is_some_and(|role| role != Role::Pawn)
}

fn read(position: &Chess, line: &[String]) -> Result<Vec<Move>, BrokenLine> {
    let mut position = position.clone();
    line.iter()
        .map(|text| {
            let uci: UciMove = text.parse().map_err(|_| BrokenLine)?;
            let played = uci.to_move(&position).map_err(|_| BrokenLine)?;
            position.play_unchecked(played);
            Ok(played)
        })
        .collect()
}

/// O que se ganha capturando com `played`, contando as trocas na mesma casa: uma
/// de cada vez, com a peça mais barata, e cada lado para quando não vale a pena.
fn exchange(position: &Chess, played: Move) -> i32 {
    let promoted = played.promotion().map_or(0, |role| value(role) - 1);
    let gain = played.capture().map_or(0, value) + promoted;
    let mut after = position.clone();
    after.play_unchecked(played);
    let cheapest = after
        .legal_moves()
        .into_iter()
        .filter(|answer| answer.is_capture() && answer.to() == played.to())
        // O rei só recaptura por último. Entre promoções, a dama.
        .min_by_key(|answer| {
            let mover = if answer.role() == Role::King { 99 } else { value(answer.role()) };
            (mover, -answer.promotion().map_or(0, value))
        });
    gain - cheapest.map_or(0, |answer| exchange(&after, answer).max(0))
}

/// Os pontos de `color` menos os do adversário.
fn material(position: &Chess, color: Color) -> i32 {
    let board = position.board();
    let points = |color: Color| -> i32 {
        Role::ALL.into_iter().map(|role| value(role) * board.by_piece(role.of(color)).count() as i32).sum()
    };
    points(color) - points(!color)
}

/// O material no fim da linha. Só vale depois de um lance calmo, para não parar no meio de uma troca.
fn material_after(position: &Chess, line: &[Move], color: Color) -> i32 {
    let mut position = position.clone();
    let mut result = material(&position, color);
    for &played in line {
        position.play_unchecked(played);
        if !played.is_capture() && !played.is_promotion() {
            result = material(&position, color);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use shakmaty::CastlingMode;
    use shakmaty::fen::Fen;

    use super::*;
    use crate::analysis::EngineLine;

    /// Um lance de uma partida real, com o tipo que o protótipo deste detector deu.
    #[derive(Deserialize)]
    struct Case {
        fen: String,
        jogado: String,
        antes: Saved,
        /// `None` quando a partida acabou neste lance.
        depois: Option<Saved>,
        esperado: Option<String>,
    }

    #[derive(Deserialize)]
    struct Saved {
        cp: Option<i32>,
        mate: Option<i32>,
        pv: Vec<String>,
    }

    impl Saved {
        fn evaluation(self) -> PositionEvaluation {
            let score = self.mate.map_or_else(|| Score::Cp(self.cp.unwrap()), Score::Mate);
            PositionEvaluation { score, depth: 1, lines: vec![EngineLine { score, moves: self.pv }] }
        }
    }

    fn position(fen: &str) -> Chess {
        fen.parse::<Fen>().unwrap().into_position(CastlingMode::Standard).unwrap()
    }

    fn move_in(position: &Chess, uci: &str) -> Move {
        uci.parse::<UciMove>().unwrap().to_move(position).unwrap()
    }

    #[test]
    fn agrees_with_the_real_cases() {
        let cases: Vec<Case> = serde_json::from_str(include_str!("cases.json")).unwrap();
        assert_eq!(cases.len(), 152);
        for case in cases {
            let before = position(&case.fen);
            let played = move_in(&before, &case.jogado);
            let mut after = before.clone();
            after.play_unchecked(played);
            let reply = case.depois.map_or_else(
                || PositionEvaluation {
                    score: Score::of_finished_game(&after).unwrap(),
                    depth: 0,
                    lines: Vec::new(),
                },
                Saved::evaluation,
            );
            let found = mistake(&before, played, &case.antes.evaluation(), &reply).unwrap();
            let name = found.map(|mistake| match mistake.kind {
                Some(Kind::AllowedMate) => "levou_mate",
                Some(Kind::MissedMate) => "perdeu_mate",
                Some(Kind::HungPiece) => "peca_de_graca",
                Some(Kind::MissedCapture) => "nao_capturou",
                Some(Kind::LostSequence) => "perdeu_em_sequencia",
                Some(Kind::MissedSequence) => "nao_viu_sequencia",
                None => "sem_explicacao",
            });
            assert_eq!(name, case.esperado.as_deref(), "{} {}", case.fen, case.jogado);
        }
    }

    #[test]
    fn counts_the_whole_exchange() {
        let gain = |fen: &str, uci: &str| {
            let position = position(fen);
            exchange(&position, move_in(&position, uci))
        };
        // Cavalo solto; cavalo defendido por peão; dama defendida, atacada por um peão.
        assert_eq!(gain("4k3/8/8/3n4/8/8/8/3RK3 w - - 0 1", "d1d5"), 3);
        assert_eq!(gain("4k3/8/4p3/3n4/8/8/8/3RK3 w - - 0 1", "d1d5"), -2);
        assert_eq!(gain("4k3/8/4p3/3q4/2P5/8/8/4K3 w - - 0 1", "c4d5"), 8);
        // O peão vale 1 e a dama que nasce, mais 8.
        assert_eq!(gain("1n2k3/P7/8/8/8/8/8/4K3 w - - 0 1", "a7b8q"), 11);
    }

    #[test]
    fn a_line_that_cannot_be_played_is_reported() {
        let start = Chess::default();
        let evaluation = |cp: i32, uci: &str| PositionEvaluation {
            score: Score::Cp(cp),
            depth: 1,
            lines: vec![EngineLine { score: Score::Cp(cp), moves: vec![uci.into()] }],
        };
        let played = move_in(&start, "e2e4");
        let found = mistake(&start, played, &evaluation(0, "e2e5"), &evaluation(-400, "e7e5"));
        assert_eq!(found, Err(BrokenLine));
        assert_eq!(mistake(&start, played, &evaluation(0, "e2e5"), &evaluation(-20, "x")), Ok(None));
    }
}
