// Acha as casas citadas num texto ("o peão de e7"), para mostrá-las no tabuleiro.
// Reconhece pela escrita: assim nenhum texto do material precisa de marcação.

export interface TextPart {
  text: string;
  /** A casa citada neste pedaço. */
  square?: string;
}

const PIECE = 'peão|cavalo|bispo|torre|dama|rei|pawn|knight|bishop|rook|queen|king';
const SQUARE = '[a-h][1-8]';
// Com o nome da peça junto, o pedaço todo reage ao mouse: "peão de e7", "e7 pawn".
// Letras e números vizinhos ficam de fora, para não achar "e4" dentro de "Nxe4+".
const CITED = new RegExp(
  `(?<![\\p{L}\\d])(?:(?:${PIECE}) (?:(?:de|em|da casa|na casa|on|from) )?)?(${SQUARE})(?: (?:${PIECE}))?(?![\\p{L}\\d])`,
  'giu',
);

export function splitSquares(text: string): TextPart[] {
  const parts: TextPart[] = [];
  let end = 0;
  for (const match of text.matchAll(CITED)) {
    if (match.index > end) parts.push({ text: text.slice(end, match.index) });
    parts.push({ text: match[0], square: match[1]!.toLowerCase() });
    end = match.index + match[0].length;
  }
  if (end < text.length) parts.push({ text: text.slice(end) });
  return parts;
}
