//! Ensino de aberturas: o material pronto e o que a tela mostra dele.
//!
//! - `material`: o arquivo com posições, explicações e aulas;
//! - `study`: uma posição do estudo, com a explicação do último lance;
//! - `lesson`: a aula do Coach, passo a passo;
//! - `guided`: a aula em que a pessoa joga a linha inteira;
//! - `training`: o adversário do Treinador.
//!
//! O material é gerado uma vez por `scripts/aberturas` e vai dentro do programa.

mod guided;
mod lesson;
mod material;
mod study;
mod training;

pub use lesson::{ChapterSummary, LessonView, asked_lines, chapter_summaries, lesson};
pub use material::{Opening, Side, Text, find, openings};
pub use study::{StudyView, Verdict, position_key, study};
pub use training::{Level, replies_outside, reply, reply_outside};
