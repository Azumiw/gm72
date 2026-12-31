//! A aula do Coach: a lista de passos de um capítulo.
//!
//! A linha principal vai do começo ao fim. Antes de um lance importante há uma
//! pergunta; depois dele, às vezes, um desvio curto que volta ao mesmo lance.
//! Nunca há um desvio dentro de outro.

use serde::Serialize;

use super::guided::{GuidedView, guided};
use super::material::{Chapter, Opening, Side, Text};
use super::study::{ChoiceView, StudyView, study, study_with};

#[derive(Debug, Serialize)]
pub struct ChapterSummary {
    pub id: String,
    pub name: Text,
    /// Lances do capítulo depois dos que definem a abertura.
    pub move_count: usize,
    /// Dá para começar jogando a linha sozinho.
    pub guided: bool,
}

#[derive(Debug, Serialize)]
pub struct LessonView {
    pub opening: String,
    pub side: Side,
    pub chapter: String,
    pub name: Text,
    pub steps: Vec<Step>,
    /// Quantos lances definem a abertura e não são estudados.
    pub start_ply: usize,
    /// Quando existe, a tela usa esta aula no lugar dos passos.
    pub guided: Option<GuidedView>,
}

#[derive(Debug, Serialize)]
pub struct Step {
    #[serde(flatten)]
    pub kind: StepKind,
    pub view: StudyView,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StepKind {
    Intro {
        text: Vec<Text>,
    },
    /// O tabuleiro espera quem está aprendendo mover uma peça.
    Ask {
        question: Text,
        answer: String,
    },
    Move,
    Detour {
        /// O lance que abre o desvio, com a frequência dele.
        entry: Box<ChoiceView>,
        /// Lances da linha principal antes do desvio.
        base: usize,
    },
    /// De volta ao lance da linha principal, depois de um desvio.
    Back,
    End {
        ideas: Vec<Text>,
        setup: Text,
        plan: Text,
    },
}

pub fn chapter_summaries(opening: &Opening, side: Side) -> Vec<ChapterSummary> {
    opening
        .side(side)
        .chapters
        .iter()
        .map(|chapter| ChapterSummary {
            id: chapter.id.clone(),
            name: chapter.name.clone(),
            move_count: chapter.moves.len(),
            guided: chapter.guided.is_some(),
        })
        .collect()
}

pub fn lesson(opening: &Opening, side: Side, chapter_id: &str) -> Option<LessonView> {
    let chapter = opening.side(side).chapters.iter().find(|chapter| chapter.id == chapter_id)?;
    Some(LessonView {
        opening: opening.id.clone(),
        side,
        chapter: chapter.id.clone(),
        name: chapter.name.clone(),
        steps: steps(opening, side, chapter)?,
        start_ply: opening.start.len(),
        guided: match &chapter.guided {
            Some(script) => Some(guided(opening, side, chapter, script)?),
            None => None,
        },
    })
}

/// As posições das perguntas de um capítulo: os lances mais importantes dele.
pub fn asked_lines(opening: &Opening, side: Side, chapter_id: &str) -> Vec<Vec<String>> {
    let chapter = opening.side(side).chapters.iter().find(|chapter| chapter.id == chapter_id);
    let lines = |chapter: &Chapter| {
        chapter.asks.iter().map(|ask| [&opening.start, &chapter.moves[..ask.ply]].concat()).collect()
    };
    chapter.map(lines).unwrap_or_default()
}

fn steps(opening: &Opening, side: Side, chapter: &Chapter) -> Option<Vec<Step>> {
    let mut path = opening.start.clone();
    let mut steps = vec![Step {
        kind: StepKind::Intro { text: chapter.intro.clone() },
        view: study(opening, side, &path)?,
    }];
    for (ply, uci) in chapter.moves.iter().enumerate() {
        if let Some(ask) = chapter.asks.iter().find(|ask| ask.ply == ply) {
            steps.push(Step {
                kind: StepKind::Ask { question: ask.question.clone(), answer: uci.clone() },
                view: study(opening, side, &path)?,
            });
        }
        let before = path.clone();
        path.push(uci.clone());
        steps.push(Step { kind: StepKind::Move, view: study(opening, side, &path)? });

        for detour in chapter.detours.iter().filter(|detour| detour.ply == ply) {
            let mut branch = before.clone();
            let mut entry: Option<ChoiceView> = None;
            for step in &detour.steps {
                branch.push(step.uci.clone());
                let view = study_with(opening, side, &branch, step.comment.as_ref(), step.score.as_ref())?;
                // Só o primeiro lance do desvio tem frequência: os outros podem estar fora da árvore.
                if entry.is_none() {
                    entry = view.choice.clone();
                }
                steps.push(Step {
                    kind: StepKind::Detour { entry: Box::new(entry.clone()?), base: before.len() },
                    view,
                });
            }
            steps.push(Step { kind: StepKind::Back, view: study(opening, side, &path)? });
        }
    }
    steps.push(Step {
        kind: StepKind::End {
            ideas: chapter.ideas.clone(),
            setup: chapter.setup.clone(),
            plan: chapter.plan.clone(),
        },
        view: study(opening, side, &path)?,
    });
    Some(steps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::openings::openings;

    #[test]
    fn every_chapter_can_be_followed_to_the_end() {
        for opening in openings() {
            for side in [Side::White, Side::Black] {
                let chapters = chapter_summaries(opening, side);
                assert!(chapters.len() >= 9);
                for chapter in chapters {
                    let lesson = lesson(opening, side, &chapter.id).expect("capítulo quebrado");
                    assert!(matches!(lesson.steps[0].kind, StepKind::Intro { .. }));
                    assert!(matches!(lesson.steps.last().unwrap().kind, StepKind::End { .. }));
                    for (index, step) in lesson.steps.iter().enumerate() {
                        assert!(step.view.position.evaluation.is_some(), "{} passo {index}", chapter.id);
                        if index > 0 && !matches!(step.kind, StepKind::Ask { .. }) {
                            assert!(step.view.comment.is_some(), "{} passo {index}", chapter.id);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_detour_returns_to_the_move_it_left() {
        let lesson = lesson(&openings()[0], Side::Black, "main").unwrap();
        let last_san = |step: &Step| step.view.moves.last().unwrap().san.clone();
        let mut main_move = String::new();
        let mut detours = 0;
        for step in &lesson.steps {
            match &step.kind {
                StepKind::Move => main_move = last_san(step),
                StepKind::Back => {
                    detours += 1;
                    assert_eq!(last_san(step), main_move);
                }
                _ => {}
            }
        }
        assert_eq!(detours, 2);
    }

    #[test]
    fn questions_are_answered_with_the_taught_move() {
        for opening in openings() {
            for side in [Side::White, Side::Black] {
                for chapter in &opening.side(side).chapters {
                    let lesson = lesson(opening, side, &chapter.id).unwrap();
                    for step in &lesson.steps {
                        if let StepKind::Ask { answer, .. } = &step.kind {
                            assert!(
                                step.view
                                    .next
                                    .iter()
                                    .any(|choice| choice.mine && choice.played.uci == *answer)
                            );
                        }
                    }
                }
            }
        }
    }
}
