//! O arquivo de material: formato e leitura.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use shakmaty::{Chess, Color};

use crate::analysis::{Score, fen_of};

/// Uma abertura por arquivo. Para acrescentar outra, inclua o arquivo aqui.
const FILES: &[&str] = &[include_str!("../../openings/scandinavian.json")];

/// Um texto nos dois idiomas do app.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Text {
    pub pt: String,
    pub en: String,
}

#[derive(Debug, Deserialize)]
pub struct Opening {
    pub id: String,
    pub name: Text,
    /// Lances que definem a abertura, em UCI. O estudo começa depois deles.
    pub start: Vec<String>,
    /// Nomes das variações, por posição.
    pub names: HashMap<String, Text>,
    pub sides: Sides,
}

#[derive(Debug, Deserialize)]
pub struct Sides {
    white: SideMaterial,
    black: SideMaterial,
}

/// A cor de quem está aprendendo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    White,
    Black,
}

impl Side {
    pub fn color(self) -> Color {
        match self {
            Side::White => Color::White,
            Side::Black => Color::Black,
        }
    }

    /// Como é guardado no progresso.
    pub fn name(self) -> &'static str {
        match self {
            Side::White => "white",
            Side::Black => "black",
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct SideMaterial {
    pub chapters: Vec<Chapter>,
    /// Por posição, sem os contadores de lances: assim ordens diferentes de
    /// lances que chegam ao mesmo lugar usam a mesma explicação.
    pub positions: HashMap<String, Node>,
}

#[derive(Debug, Deserialize)]
pub struct Node {
    /// Valor da posição com o melhor lance.
    pub best: RawScore,
    /// Lances com continuação. Na vez de quem aprende, o primeiro é o ensinado.
    pub next: Vec<String>,
    pub moves: HashMap<String, ExplainedMove>,
}

#[derive(Debug, Deserialize)]
pub struct ExplainedMove {
    pub score: RawScore,
    /// Chance de vitória perdida em relação ao melhor lance, de 0 a 100.
    pub loss: f64,
    /// Parte das partidas em que o lance aparece: iniciantes e 1400 a 2000.
    pub share: [f64; 2],
    #[serde(flatten)]
    pub comment: Comment,
}

#[derive(Debug, Deserialize)]
pub struct Comment {
    pub pt: CommentText,
    pub en: CommentText,
    #[serde(default)]
    pub arrows: Vec<String>,
    #[serde(default)]
    pub squares: Vec<String>,
    pub principle: Option<String>,
    #[serde(default)]
    pub trap: bool,
}

/// Lances citados vêm como `[Nf3|e4,c7c5,g1f3]`: a sigla e o caminho até ele.
#[derive(Debug, Deserialize)]
pub struct CommentText {
    pub text: String,
    pub care: Option<String>,
    pub more: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Chapter {
    pub id: String,
    pub name: Text,
    pub moves: Vec<String>,
    pub intro: Vec<Text>,
    pub asks: Vec<Ask>,
    pub detours: Vec<Detour>,
    pub ideas: Vec<Text>,
    pub setup: Text,
    pub plan: Text,
    /// A aula em que a pessoa joga a linha inteira. Sem ela, vale o passo a passo.
    pub guided: Option<GuidedScript>,
}

/// Os textos da aula guiada. Os lances são os do capítulo.
#[derive(Debug, Deserialize)]
pub struct GuidedScript {
    pub goal: Text,
    pub tasks: Vec<Task>,
    /// Lances iguais aos da aula principal, no começo do capítulo. Zero se tudo é novo.
    pub new_from: usize,
    /// Uma aula quase igual à principal começa pela tentativa, sem "Assistir".
    pub watch: bool,
    /// Um por lance que define a abertura: a aula começa do tabuleiro inicial.
    pub start: Vec<MoveScript>,
    /// Um por lance do capítulo.
    pub moves: Vec<MoveScript>,
    pub mistakes: Vec<Mistake>,
    pub why: Why,
    pub surprises: Vec<Surprise>,
}

/// Um dos objetivos da abertura, que dá sentido a vários lances.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub name: Text,
    pub text: Text,
}

#[derive(Debug, Deserialize)]
pub struct MoveScript {
    /// O motivo do lance, em uma frase.
    pub say: Text,
    /// Índice em `tasks`.
    pub task: Option<usize>,
    /// O que o lance anterior mudou. Só nos lances de quem aprende.
    pub hint: Option<Text>,
}

/// Um caminho que sai da linha no lugar do lance `ply`.
#[derive(Debug, Deserialize)]
pub struct Branch {
    pub ply: usize,
    pub line: Vec<String>,
    /// Valor da posição no fim de `line`.
    pub score: RawScore,
}

/// Um erro comum de quem aprende, com a resposta que o castiga.
#[derive(Debug, Deserialize)]
pub struct Mistake {
    #[serde(flatten)]
    pub branch: Branch,
    pub text: Text,
    #[serde(default)]
    pub arrows: Vec<String>,
    #[serde(default)]
    pub squares: Vec<String>,
}

/// A única pergunta respondida com botões, feita depois do lance `ply`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Why {
    pub ply: usize,
    pub question: Text,
    pub options: Vec<WhyOption>,
    /// A explicação que aparece depois do acerto.
    pub right: Text,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhyOption {
    pub text: Text,
    /// Por que a opção está errada. A certa não tem.
    pub reply: Option<Text>,
}

/// O adversário joga outra coisa; o último lance de `line` é a resposta.
#[derive(Debug, Deserialize)]
pub struct Surprise {
    #[serde(flatten)]
    pub branch: Branch,
    pub question: Text,
    pub result: Text,
}

/// "O que você jogaria aqui?", feita antes do lance `ply` do capítulo.
#[derive(Debug, Deserialize)]
pub struct Ask {
    pub ply: usize,
    #[serde(flatten)]
    pub question: Text,
}

/// Outro caminho no lugar do lance `ply`: um erro comum ou uma armadilha.
#[derive(Debug, Deserialize)]
pub struct Detour {
    pub ply: usize,
    pub steps: Vec<DetourStep>,
}

/// Sem comentário próprio, vale o da posição.
#[derive(Debug, Deserialize)]
pub struct DetourStep {
    pub uci: String,
    pub score: Option<RawScore>,
    #[serde(flatten)]
    pub comment: Option<Comment>,
}

/// Centésimos de peão, ou `"#3"` para mate. Sempre do lado das brancas.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum RawScore {
    Cp(i32),
    Mate(String),
}

impl RawScore {
    pub fn score(&self) -> Score {
        match self {
            RawScore::Cp(value) => Score::Cp(*value),
            RawScore::Mate(text) => {
                Score::Mate(text.trim_start_matches('#').parse().expect("mate inválido no material"))
            }
        }
    }
}

impl Opening {
    pub fn side(&self, side: Side) -> &SideMaterial {
        match side {
            Side::White => &self.sides.white,
            Side::Black => &self.sides.black,
        }
    }
}

/// A posição sem os contadores de lances, que é a chave do material.
pub fn key_of(position: &Chess) -> String {
    let fen = fen_of(position);
    fen.splitn(5, ' ').take(4).collect::<Vec<_>>().join(" ")
}

/// Lido na primeira vez em que alguém abre a aba, para não atrasar o início do app.
pub fn openings() -> &'static [Opening] {
    static OPENINGS: OnceLock<Vec<Opening>> = OnceLock::new();
    OPENINGS.get_or_init(|| {
        FILES.iter().map(|file| serde_json::from_str(file).expect("material de abertura inválido")).collect()
    })
}

pub fn find(id: &str) -> Option<&'static Opening> {
    openings().iter().find(|opening| opening.id == id)
}
