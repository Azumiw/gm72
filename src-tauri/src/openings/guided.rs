//! A aula guiada: ver a linha uma vez, jogá-la com ajuda e depois sozinho.
//!
//! Aqui só se juntam os textos às posições. Quem aprende joga todos os lances
//! dele, então a tela precisa da linha inteira de uma vez.

use serde::Serialize;

use super::material::{Branch, Chapter, GuidedScript, Opening, Side, Task, Text, Why};
use super::study::{StudyView, study, study_with};

#[derive(Debug, Serialize)]
pub struct GuidedView {
    pub goal: Text,
    pub tasks: Vec<Task>,
    /// A posição antes do primeiro lance do capítulo.
    pub start: StudyView,
    pub moves: Vec<GuidedMove>,
    pub mistakes: Vec<MistakeView>,
    pub why: Why,
    pub surprises: Vec<SurpriseView>,
}

#[derive(Debug, Serialize)]
pub struct GuidedMove {
    /// A posição depois do lance.
    pub view: StudyView,
    /// É de quem está aprendendo.
    pub mine: bool,
    pub say: Text,
    /// Índice em `tasks`.
    pub task: Option<usize>,
    pub hint: Option<Text>,
}

#[derive(Debug, Serialize)]
pub struct MistakeView {
    /// O lance da linha que a pessoa deveria ter jogado.
    pub ply: usize,
    /// O erro, em UCI.
    pub played: String,
    /// A posição depois do castigo.
    pub view: StudyView,
    pub text: Text,
    pub arrows: Vec<(String, String)>,
    pub squares: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct SurpriseView {
    /// A posição antes do lance inesperado.
    pub before: StudyView,
    /// A posição em que a pessoa responde.
    pub asked: StudyView,
    pub answer: String,
    pub after: StudyView,
    pub question: Text,
    pub result: Text,
}

pub fn guided(opening: &Opening, side: Side, chapter: &Chapter, script: &GuidedScript) -> Option<GuidedView> {
    let line_to = |ply: usize| [opening.start.as_slice(), &chapter.moves[..ply]].concat();
    let end_of = |branch: &Branch| {
        let line = [line_to(branch.ply), branch.line.clone()].concat();
        study_with(opening, side, &line, None, Some(&branch.score))
    };

    let start = study(opening, side, &line_to(0))?;
    let mut moves = Vec::with_capacity(chapter.moves.len());
    for (ply, texts) in script.moves.iter().enumerate() {
        let view = study(opening, side, &line_to(ply + 1))?;
        moves.push(GuidedMove {
            mine: view.choice.as_ref()?.mine,
            view,
            say: texts.say.clone(),
            task: texts.task,
            hint: texts.hint.clone(),
        });
    }
    let mistakes = script
        .mistakes
        .iter()
        .map(|mistake| {
            Some(MistakeView {
                ply: mistake.branch.ply,
                played: mistake.branch.line.first()?.clone(),
                view: end_of(&mistake.branch)?,
                text: mistake.text.clone(),
                arrows: mistake
                    .arrows
                    .iter()
                    .map(|arrow| (arrow[..2].to_owned(), arrow[2..].to_owned()))
                    .collect(),
                squares: mistake.squares.clone(),
            })
        })
        .collect::<Option<_>>()?;
    let surprises = script
        .surprises
        .iter()
        .map(|surprise| {
            let (answer, unexpected) = surprise.branch.line.split_last()?;
            Some(SurpriseView {
                before: study(opening, side, &line_to(surprise.branch.ply))?,
                asked: study(opening, side, &[line_to(surprise.branch.ply), unexpected.to_vec()].concat())?,
                answer: answer.clone(),
                after: end_of(&surprise.branch)?,
                question: surprise.question.clone(),
                result: surprise.result.clone(),
            })
        })
        .collect::<Option<_>>()?;
    Some(GuidedView {
        goal: script.goal.clone(),
        tasks: script.tasks.clone(),
        start,
        moves,
        mistakes,
        why: script.why.clone(),
        surprises,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::openings::{lesson, openings};

    fn every_guided_lesson() -> Vec<(Side, GuidedView)> {
        let opening = &openings()[0];
        let mut found = Vec::new();
        for side in [Side::White, Side::Black] {
            for chapter in opening.side(side).chapters.iter().filter(|chapter| chapter.guided.is_some()) {
                let view = lesson(opening, side, &chapter.id).expect("aula quebrada").guided;
                let view = view.expect("a aula guiada sumiu");
                assert_eq!(view.moves.len(), chapter.moves.len());
                found.push((side, view));
            }
        }
        assert!(!found.is_empty());
        found
    }

    fn words(text: &str) -> usize {
        text.split_whitespace().count()
    }

    #[test]
    fn the_texts_are_short() {
        for (_, lesson) in every_guided_lesson() {
            for language in [|text: &Text| text.pt.clone(), |text: &Text| text.en.clone()] {
                let tasks: usize = lesson.tasks.iter().map(|task| words(&language(&task.text))).sum();
                assert!(words(&language(&lesson.goal)) + tasks <= 40);
                for played in &lesson.moves {
                    assert!(words(&language(&played.say)) <= 15, "{}", language(&played.say));
                }
            }
        }
    }

    #[test]
    fn hints_never_name_the_answer() {
        for (_, lesson) in every_guided_lesson() {
            for played in &lesson.moves {
                assert_eq!(played.mine, played.hint.is_some(), "dica no lance errado");
                let Some(hint) = &played.hint else { continue };
                let answer = played.view.moves.last().unwrap();
                for text in [&hint.pt, &hint.en] {
                    assert!(!text.contains(&answer.to), "a dica entrega {}: {text}", answer.san);
                }
            }
        }
    }

    #[test]
    fn every_move_of_the_learner_is_the_taught_one() {
        for (side, lesson) in every_guided_lesson() {
            let mut before = &lesson.start;
            for played in &lesson.moves {
                let answer = &played.view.moves.last().unwrap().uci;
                assert_eq!(played.mine, before.next[0].mine, "{side:?} {answer}");
                if played.mine {
                    assert_eq!(before.next[0].played.uci, *answer, "{side:?}");
                }
                assert!(played.task.is_none_or(|task| task < lesson.tasks.len()));
                before = &played.view;
            }
        }
    }

    #[test]
    fn detours_start_from_the_line_and_have_an_answer() {
        for (_, lesson) in every_guided_lesson() {
            for mistake in &lesson.mistakes {
                assert!(lesson.moves[mistake.ply].mine, "só quem aprende erra na aula");
                assert_ne!(lesson.moves[mistake.ply].view.moves.last().unwrap().uci, mistake.played);
                assert!(mistake.view.position.evaluation.is_some());
            }
            for surprise in &lesson.surprises {
                assert_eq!(surprise.asked.next[0].played.uci, surprise.answer);
                assert!(surprise.asked.next[0].mine);
                assert!(!surprise.question.pt.is_empty());
            }
            assert!(lesson.moves[lesson.why.ply].mine);
            assert_eq!(lesson.why.options.iter().filter(|option| option.reply.is_none()).count(), 1);
        }
    }
}
