// Ícones das classificações, desenhados para o gm72. São texto SVG porque o
// mesmo desenho aparece na lista (HTML) e em cima do tabuleiro (chessground).
import type { MoveClass } from './api';

export const MOVE_CLASSES: MoveClass[] = ['best', 'excellent', 'good', 'inaccuracy', 'mistake', 'blunder'];

const symbol = (text: string, size: number) =>
  `<text x="50" y="${50 + size * 0.36}" font-size="${size}" font-weight="800" text-anchor="middle" font-family="Segoe UI, sans-serif" fill="#fff">${text}</text>`;

const stroke = (path: string) =>
  `<path d="${path}" fill="none" stroke="#fff" stroke-width="11" stroke-linecap="round" stroke-linejoin="round"/>`;

const DRAWINGS: Record<MoveClass, string> = {
  best: '<path d="M50 18l9.7 20.6 22.7 2.9-16.7 15.6 4.3 22.4L50 68.6 30 79.5l4.3-22.4-16.7-15.6 22.7-2.9z" fill="#fff"/>',
  excellent: stroke('M29 49l21-20 21 20M29 72l21-20 21 20'),
  good: stroke('M28 52l15 15 30-33'),
  inaccuracy: symbol('?!', 58),
  mistake: symbol('?', 66),
  blunder: symbol('??', 58),
};

/** Desenho em uma área de 100 x 100. */
export function classIconSvg(moveClass: MoveClass): string {
  return `<circle cx="50" cy="50" r="48" style="fill: var(--class-${moveClass})"/>${DRAWINGS[moveClass]}`;
}
