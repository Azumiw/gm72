// Diz um lance em palavras ("Cavalo captura peão em e5"), para quem ainda não lê a notação.
import type { Color, EngineLine, Move, Piece, Situation } from './api';
import { t } from './i18n/index.svelte';

const pieceInSentence = (piece: Piece) => t(`piece.${piece}`).toLowerCase();

export function describeMove(move: Move): string {
  let text: string;
  if (move.castling) {
    text = t(`say.castling_${move.castling}`);
  } else {
    // A casa de origem só aparece quando sem ela haveria dúvida.
    const piece = move.ambiguous ? t('say.piece_from', { piece: t(`piece.${move.piece}`), from: move.from }) : t(`piece.${move.piece}`);
    text = move.captured
      ? t('say.captures', { piece, captured: pieceInSentence(move.captured), to: move.to })
      : t('say.moves', { piece, to: move.to });
  }
  if (move.promotion) text = t('say.promotes', { move: text, piece: pieceInSentence(move.promotion) });
  if (move.mate) return t('say.mate', { move: text });
  return move.check ? t('say.check', { move: text }) : text;
}

/** Quem está melhor: "Brancas um pouco melhor", "Posição equilibrada"… */
export function describeSituation(situation: Situation, mateIn: number): string {
  const side = t(situation.white ? 'common.white' : 'common.black');
  return t(`situation.${situation.level}`, { side, moves: mateIn });
}

/** Como a abertura terminou para quem treinou. Cada resultado tem a sua mensagem. */
export function openingResult({ level, white }: Situation, side: Color) {
  if (level === 'balanced' || level === 'draw') return 'balanced';
  if (white !== (side === 'white')) return level === 'slight' ? 'behind' : 'losing';
  return level === 'slight' || level === 'clear' ? level : 'winning';
}

/** O que a sugestão vale perto da melhor: "Tão bom quanto", "Bem pior"… */
export function describeComparison(line: EngineLine): string {
  const moves = line.score.kind === 'mate' ? Math.abs(line.score.value) : 0;
  // Se o próprio lance já é o mate, o nome dele diz isso.
  if (line.comparison === 'best' && moves > 0 && !line.moves[0]?.mate) return t('compare.best_mate', { moves });
  return t(`compare.${line.comparison}`, { moves });
}
