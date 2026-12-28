//! Separa um texto em partidas e encontra trechos que não são PGN válido.

use shakmaty::san::SanPlus;

/// Uma partida recortada do texto original.
#[derive(Debug, Clone, PartialEq)]
pub struct RawGame {
    /// Linhas de cabeçalho, como `[White "Morphy"]`.
    pub tags: String,
    /// Lances, comentários e variantes.
    pub movetext: String,
}

impl RawGame {
    pub fn to_pgn(&self) -> String {
        format!("{}\n{}\n", self.tags, self.movetext.trim())
    }
}

/// Texto que não foi reconhecido, com o número de lances válidos antes dele.
#[derive(Debug, Clone, PartialEq)]
pub struct UnknownToken {
    pub plies_before: usize,
    pub text: String,
}

/// Peças avulsas do texto dos lances, já sem espaços.
enum Token<'a> {
    Comment { closed: bool },
    OpenVariation,
    CloseVariation,
    Word(&'a str),
}

/// Percorre os lances devolvendo cada peça e a posição (em bytes) onde ela termina.
struct Tokenizer<'a> {
    text: &'a str,
    position: usize,
}

impl<'a> Iterator for Tokenizer<'a> {
    type Item = (Token<'a>, usize);

    fn next(&mut self) -> Option<Self::Item> {
        let rest = &self.text[self.position..];
        let start = self.position + (rest.len() - rest.trim_start().len());
        let rest = &self.text[start..];
        let first = rest.chars().next()?;

        let (token, length) = match first {
            '{' => match rest.find('}') {
                Some(end) => (Token::Comment { closed: true }, end + 1),
                None => (Token::Comment { closed: false }, rest.len()),
            },
            ';' => (Token::Comment { closed: true }, rest.find('\n').unwrap_or(rest.len())),
            '(' => (Token::OpenVariation, 1),
            ')' => (Token::CloseVariation, 1),
            _ => {
                let end = rest.find(|c: char| c.is_whitespace() || "{}();".contains(c)).unwrap_or(rest.len());
                // Um "}" solto não abre nada, mas precisa ser consumido.
                let end = end.max(first.len_utf8());
                (Token::Word(&rest[..end]), end)
            }
        };
        self.position = start + length;
        Some((token, self.position))
    }
}

fn tokenize(text: &str) -> Tokenizer<'_> {
    Tokenizer { text, position: 0 }
}

fn is_result(word: &str) -> bool {
    matches!(word, "1-0" | "0-1" | "1/2-1/2" | "½-½" | "*" | "1\u{2013}0" | "0\u{2013}1")
}

/// Tira o número do lance: "12.", "1...e5" e "1.e4" viram "", "e5" e "e4".
fn strip_move_number(word: &str) -> &str {
    let without_digits = word.trim_start_matches(|c: char| c.is_ascii_digit());
    if without_digits.len() < word.len()
        && (without_digits.is_empty() || without_digits.starts_with(['.', '…']))
    {
        without_digits.trim_start_matches(['.', '…'])
    } else {
        word.trim_start_matches(['.', '…'])
    }
}

/// Junta as linhas de texto em partidas. Uma partida nova começa num cabeçalho
/// que aparece depois de lances, ou em lances que aparecem depois do resultado.
pub fn split_games(text: &str) -> Vec<RawGame> {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n");

    let mut games = Vec::new();
    let mut tags = String::new();
    let mut movetext = String::new();
    let mut inside_comment = false;

    for line in text.lines() {
        let trimmed = line.trim();
        if !inside_comment {
            // "%" no começo da linha é um escape do padrão PGN: a linha inteira é ignorada.
            if line.starts_with('%') {
                continue;
            }
            if trimmed.starts_with('[') && trimmed.contains('"') {
                if !movetext.trim().is_empty() {
                    push_games(&mut games, &mut tags, &mut movetext);
                }
                tags.push_str(trimmed);
                tags.push('\n');
                continue;
            }
            // Linhas vazias no meio dos lances fariam o pgn-reader encerrar a partida.
            if trimmed.is_empty() {
                continue;
            }
        }
        inside_comment = comment_still_open(line, inside_comment);
        // Linhas vazias dentro de um comentário também são dispensáveis.
        if !trimmed.is_empty() {
            movetext.push_str(trimmed);
            movetext.push('\n');
        }
    }
    if !tags.is_empty() || !movetext.trim().is_empty() {
        push_games(&mut games, &mut tags, &mut movetext);
    }
    games
}

fn comment_still_open(line: &str, mut inside_comment: bool) -> bool {
    for character in line.chars() {
        match character {
            '}' => inside_comment = false,
            '{' => inside_comment = true,
            ';' if !inside_comment => return false,
            _ => {}
        }
    }
    inside_comment
}

/// Fecha a partida acumulada, separando também partidas coladas sem cabeçalho.
fn push_games(games: &mut Vec<RawGame>, tags: &mut String, movetext: &mut String) {
    let mut start = 0;
    let mut depth = 0usize;
    let mut finished_at = None;
    for (token, end) in tokenize(movetext) {
        match token {
            Token::OpenVariation => depth += 1,
            Token::CloseVariation => depth = depth.saturating_sub(1),
            Token::Comment { .. } => {}
            Token::Word(word) => {
                if let Some(cut) = finished_at.take() {
                    games.push(RawGame {
                        tags: std::mem::take(tags),
                        movetext: movetext[start..cut].trim().to_owned(),
                    });
                    start = cut;
                }
                if depth == 0 && is_result(word) {
                    finished_at = Some(end);
                }
            }
        }
    }
    games.push(RawGame { tags: std::mem::take(tags), movetext: movetext[start..].trim().to_owned() });
    movetext.clear();
}

/// Procura o primeiro texto da linha principal que não é lance, número,
/// resultado, comentário nem símbolo de avaliação.
pub fn find_unknown_token(movetext: &str) -> Option<UnknownToken> {
    let mut plies = 0;
    let mut depth = 0usize;
    for (token, _) in tokenize(movetext) {
        let word = match token {
            Token::OpenVariation => {
                depth += 1;
                continue;
            }
            Token::CloseVariation => {
                depth = depth.saturating_sub(1);
                continue;
            }
            Token::Comment { closed: true } => continue,
            Token::Comment { closed: false } => "{",
            Token::Word(word) => word,
        };
        if depth > 0 && word != "{" {
            continue;
        }
        if is_result(word) || word.starts_with('$') {
            continue;
        }
        let candidate = strip_move_number(word).trim_end_matches(['!', '?']);
        // Sobra vazia (era só o número) ou símbolos como "+-", "=" e "±".
        let is_symbol = word != "{" && word != "--" && !candidate.chars().any(char::is_alphanumeric);
        if is_symbol || matches!(candidate, "N" | "D") {
            continue;
        }
        if SanPlus::from_ascii(candidate.as_bytes()).is_ok()
            || matches!(candidate.trim_end_matches(['+', '#']), "0-0" | "0-0-0")
        {
            plies += 1;
            continue;
        }
        return Some(UnknownToken { plies_before: plies, text: word.chars().take(20).collect() });
    }
    None
}
