//! Uma posição do estudo: o que aconteceu no último lance e o que mais se joga ali.

use serde::Serialize;
use shakmaty::uci::UciMove;
use shakmaty::{Chess, Move, Position};

use super::material::{Comment, CommentText, ExplainedMove, Node, Opening, RawScore, Side, Text, key_of};
use crate::analysis::{
    MoveClass, MoveView, PositionEvaluation, PositionView, classify, describe_and_play, position_view,
};

#[derive(Debug, Clone, Serialize)]
pub struct StudyView {
    /// Todos os lances desde o início da partida.
    pub moves: Vec<MoveView>,
    pub position: PositionView,
    pub name: Option<Text>,
    /// Explicação do último lance. `None` fora do material.
    pub comment: Option<CommentView>,
    pub choice: Option<ChoiceView>,
    /// Os outros lances explicados no lugar do último.
    pub instead: Vec<ChoiceView>,
    /// Os lances que têm continuação a partir daqui.
    pub next: Vec<ChoiceView>,
}

/// Como um lance é apresentado a quem está aprendendo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// O lance que a aula ensina.
    Taught,
    Trap,
    Good,
    Inaccuracy,
    Mistake,
    Blunder,
}

impl Verdict {
    /// `loss` vai de 0 a 1. Os limites são os mesmos da análise de partidas.
    pub fn from_loss(loss: f64) -> Self {
        match classify(false, loss) {
            MoveClass::Best | MoveClass::Excellent | MoveClass::Good => Verdict::Good,
            MoveClass::Inaccuracy => Verdict::Inaccuracy,
            MoveClass::Mistake => Verdict::Mistake,
            MoveClass::Blunder => Verdict::Blunder,
        }
    }

    /// No Treinador, só um lance que estraga a partida precisa ser refeito.
    pub fn must_redo(loss: f64) -> bool {
        Self::from_loss(loss) == Verdict::Blunder
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ChoiceView {
    #[serde(rename = "move")]
    pub played: MoveView,
    /// É a vez de quem está aprendendo.
    pub mine: bool,
    pub verdict: Verdict,
    /// Ruim demais para o treino seguir. Uma armadilha leve, por exemplo, não é.
    pub redo: bool,
    /// Parte das partidas em que aparece, de 0 a 1.
    pub beginners: f64,
    pub club: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommentView {
    pub pt: CommentTextView,
    pub en: CommentTextView,
    pub arrows: Vec<(String, String)>,
    pub squares: Vec<String>,
    pub principle: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommentTextView {
    pub text: Vec<Segment>,
    pub care: Option<Vec<Segment>>,
    pub more: Option<Vec<Segment>>,
}

/// Um pedaço de frase: texto comum ou um lance que se pode ver no tabuleiro.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Segment {
    Plain {
        text: String,
    },
    Mention {
        #[serde(rename = "move")]
        played: Box<MoveView>,
        /// Lances desde a posição anterior ao comentário até este, em UCI.
        path: Vec<String>,
    },
}

/// Descreve a posição depois de `moves`. `None` se algum lance for impossível.
pub fn study(opening: &Opening, side: Side, moves: &[String]) -> Option<StudyView> {
    study_with(opening, side, moves, None, None)
}

/// Como `study`, com o texto e o valor que um desvio da aula traz para o último lance.
pub fn study_with(
    opening: &Opening,
    side: Side,
    moves: &[String],
    own_comment: Option<&Comment>,
    own_score: Option<&RawScore>,
) -> Option<StudyView> {
    let nodes = &opening.side(side).positions;
    let mut position = Chess::default();
    let mut before: Option<(Chess, Option<&Node>)> = None;
    let mut played = Vec::with_capacity(moves.len());
    let mut name = None;
    for uci in moves {
        let legal = parse(&position, uci)?;
        before = Some((position.clone(), nodes.get(&key_of(&position))));
        played.push(describe_and_play(&mut position, legal));
        name = opening.names.get(&key_of(&position)).or(name);
    }

    let last = moves.last();
    let node = nodes.get(&key_of(&position));
    let explained = last.zip(before.as_ref()).and_then(|(uci, (_, node))| node.as_ref()?.moves.get(uci));
    let comment = own_comment.or(explained.map(|explained| &explained.comment));
    let score = own_score.or(explained.map(|explained| &explained.score)).or(node.map(|node| &node.best));
    let evaluation =
        score.map(|score| PositionEvaluation { score: score.score(), depth: 0, lines: Vec::new() });

    let mut instead = Vec::new();
    let mut choice = None;
    if let (Some(last), Some((position, Some(node)))) = (last, &before) {
        let mut all = choices(node, position, side);
        if let Some(index) = all.iter().position(|other| other.played.uci == *last) {
            choice = Some(all.remove(index));
        }
        instead = all;
    }
    let next = node.map_or_else(Vec::new, |node| {
        let mut all = choices(node, &position, side);
        all.retain(|choice| node.next.contains(&choice.played.uci));
        // A ordem do material: primeiro o ensinado, ou o mais jogado.
        all.sort_by_key(|choice| node.next.iter().position(|uci| *uci == choice.played.uci));
        all
    });
    Some(StudyView {
        moves: played,
        position: position_view(&position, evaluation.as_ref()),
        name: name.cloned(),
        comment: comment.zip(before.as_ref()).map(|(comment, (before, _))| comment_view(comment, before)),
        choice,
        instead,
        next,
    })
}

/// Identifica a posição depois de `moves`. Ordens diferentes de lances que chegam
/// ao mesmo lugar dão o mesmo resultado.
pub fn position_key(moves: &[String]) -> Option<String> {
    let mut position = Chess::default();
    for uci in moves {
        position = position.clone().play(parse(&position, uci)?).ok()?;
    }
    Some(key_of(&position))
}

pub fn parse(position: &Chess, uci: &str) -> Option<Move> {
    uci.parse::<UciMove>().ok()?.to_move(position).ok()
}

/// Os lances explicados da posição, dos mais jogados para os menos.
fn choices(node: &Node, position: &Chess, side: Side) -> Vec<ChoiceView> {
    let mine = position.turn() == side.color();
    let mut result: Vec<ChoiceView> = node
        .moves
        .iter()
        .filter_map(|(uci, explained)| {
            Some(ChoiceView {
                played: describe_and_play(&mut position.clone(), parse(position, uci)?),
                mine,
                verdict: verdict(node, uci, explained, mine),
                redo: Verdict::must_redo(explained.loss / 100.0),
                beginners: explained.share[0],
                club: explained.share[1],
            })
        })
        .collect();
    result.sort_by(|a, b| {
        (b.beginners + b.club)
            .total_cmp(&(a.beginners + a.club))
            // Empates numa ordem fixa, porque a do mapa muda a cada execução.
            .then_with(|| a.played.uci.cmp(&b.played.uci))
    });
    result
}

fn verdict(node: &Node, uci: &str, explained: &ExplainedMove, mine: bool) -> Verdict {
    if mine && node.next.iter().any(|taught| taught == uci) {
        Verdict::Taught
    } else if explained.comment.trap {
        Verdict::Trap
    } else {
        Verdict::from_loss(explained.loss / 100.0)
    }
}

fn comment_view(comment: &Comment, before: &Chess) -> CommentView {
    let language = |texts: &CommentText| CommentTextView {
        text: segments(&texts.text, before),
        care: texts.care.as_ref().map(|text| segments(text, before)),
        more: texts.more.as_ref().map(|text| segments(text, before)),
    };
    CommentView {
        pt: language(&comment.pt),
        en: language(&comment.en),
        arrows: comment.arrows.iter().map(|arrow| (arrow[..2].to_owned(), arrow[2..].to_owned())).collect(),
        squares: comment.squares.clone(),
        principle: comment.principle.clone(),
    }
}

/// Separa a frase nos lances citados.
fn segments(text: &str, before: &Chess) -> Vec<Segment> {
    let mut result = Vec::new();
    let mut rest = text;
    while let Some((plain, tail)) = rest.split_once('[') {
        let Some((mention, after)) = tail.split_once(']') else { break };
        if !plain.is_empty() {
            result.push(Segment::Plain { text: plain.to_owned() });
        }
        result.push(mentioned(mention, before));
        rest = after;
    }
    if !rest.is_empty() {
        result.push(Segment::Plain { text: rest.to_owned() });
    }
    result
}

fn mentioned(mention: &str, before: &Chess) -> Segment {
    let (san, path) = mention.split_once('|').unwrap_or((mention, ""));
    let path: Vec<String> = path.split(',').filter(|uci| !uci.is_empty()).map(str::to_owned).collect();
    let mut position = before.clone();
    let mut last = None;
    for uci in &path {
        let Some(legal) = parse(&position, uci) else {
            last = None;
            break;
        };
        last = Some(describe_and_play(&mut position, legal));
    }
    match last {
        Some(played) => Segment::Mention { played: Box::new(played), path },
        // Não acontece com o material conferido; melhor a sigla do que um buraco na frase.
        None => Segment::Plain { text: san.to_owned() },
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::openings::openings;

    const SIDES: [Side; 2] = [Side::White, Side::Black];

    fn uci(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    fn check_text(segments: &[Segment], origin: &str) {
        for segment in segments {
            if let Segment::Plain { text } = segment {
                assert!(!text.contains(['[', ']', '|']), "lance citado quebrado em {origin}: {text}");
            }
        }
    }

    /// Percorre o material inteiro: todo lance precisa ser possível e ter explicação.
    #[test]
    fn every_position_of_the_material_works() {
        for opening in openings() {
            for side in SIDES {
                let nodes = &opening.side(side).positions;
                let mut seen = HashSet::new();
                let mut pending = vec![opening.start.clone()];
                while let Some(path) = pending.pop() {
                    let view = study(opening, side, &path).expect("lance impossível");
                    let mut position = Chess::default();
                    for uci in &path {
                        position.play_unchecked(parse(&position, uci).unwrap());
                    }
                    let key = key_of(&position);
                    let Some(node) = nodes.get(&key) else { continue };
                    if !seen.insert(key) {
                        continue;
                    }
                    assert_eq!(view.next.len(), node.next.len(), "{path:?}");
                    for uci in node.moves.keys() {
                        let line = [path.clone(), vec![uci.clone()]].concat();
                        let view = study(opening, side, &line).expect("lance impossível");
                        let comment = view.comment.expect("lance sem explicação");
                        for texts in [&comment.pt, &comment.en] {
                            for part in [Some(&texts.text), texts.care.as_ref(), texts.more.as_ref()] {
                                check_text(part.map_or(&[], Vec::as_slice), &format!("{line:?}"));
                            }
                        }
                        assert!(view.position.evaluation.is_some());
                        assert!(view.choice.is_some());
                        if node.next.contains(uci) {
                            pending.push(line);
                        }
                    }
                }
                assert_eq!(seen.len(), nodes.len(), "há posições a que não se chega");
            }
        }
    }

    #[test]
    fn describes_a_known_trap() {
        let view = study(&openings()[0], Side::Black, &uci("e2e4 d7d5 e4d5 d8d5 b1c3 d5c6")).unwrap();
        let choice = view.choice.unwrap();
        assert_eq!(choice.verdict, Verdict::Trap);
        assert!(choice.mine);
        assert_eq!(view.name.unwrap().en, "Mieses-Kotrč Variation");
        let taught = view.instead.iter().find(|other| other.verdict == Verdict::Taught).unwrap();
        assert_eq!(taught.played.san, "Qa5");
        let mention = view.comment.unwrap().pt.text.into_iter().find_map(|segment| match segment {
            Segment::Mention { played, path } => Some((played.san, path)),
            Segment::Plain { .. } => None,
        });
        assert_eq!(mention, Some(("Bb5".to_owned(), uci("d5c6 f1b5"))));
    }

    #[test]
    fn another_move_order_finds_the_same_explanations() {
        // 1. e4 Nc6 2. d4 d5 3. exd5 Qxd5 chega à mesma posição de 1. e4 d5 2. exd5 Qxd5 3. d4 Nc6.
        let usual = study(&openings()[0], Side::Black, &uci("e2e4 d7d5 e4d5 d8d5 d2d4 b8c6")).unwrap();
        let other = study(&openings()[0], Side::Black, &uci("e2e4 b8c6 d2d4 d7d5 e4d5 d8d5")).unwrap();
        assert!(!usual.next.is_empty());
        assert_eq!(usual.next.len(), other.next.len());
    }

    #[test]
    fn outside_the_material_there_is_no_text() {
        let view = study(&openings()[0], Side::Black, &uci("e2e4 d7d5 e4d5 h7h5")).unwrap();
        assert!(view.comment.is_none());
        assert!(view.position.evaluation.is_none());
        assert!(study(&openings()[0], Side::Black, &uci("e2e5")).is_none());
    }
}
