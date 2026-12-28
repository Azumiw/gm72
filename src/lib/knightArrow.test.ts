import { expect, test } from 'vitest';
import { knightArrowPath } from './knightArrow';

/** Linha como o chessground faz: do centro de uma casa até perto do centro da outra. */
function arrow(dx: number, dy: number, margin = 0.25) {
  const scale = 1 - margin / Math.hypot(dx, dy);
  return knightArrowPath(0, 0, dx * scale, dy * scale);
}

/** Pontos do caminho, a partir de 0,0. */
function corners(path: string | null) {
  const [, first, a, second, b] = path!.match(/^M0 0([VH])(\S+?)([VH])(\S+)$/)!;
  return [first, Number(a), second, Number(Number(b).toFixed(6))];
}

test('setas de cavalo andam duas casas e viram uma', () => {
  expect(corners(arrow(1, -2))).toEqual(['V', -2, 'H', 0.75]);
  expect(corners(arrow(-1, 2))).toEqual(['V', 2, 'H', -0.75]);
  expect(corners(arrow(2, 1))).toEqual(['H', 2, 'V', 0.75]);
  expect(corners(arrow(-2, -1))).toEqual(['H', -2, 'V', -0.75]);
});

test('as outras setas continuam retas', () => {
  for (const [dx, dy] of [[0, 2], [2, 0], [2, 2], [1, 1], [4, 2], [3, 1], [0, 0]] as const) {
    expect(knightArrowPath(0, 0, dx, dy)).toBe(null);
    if (dx || dy) expect(arrow(dx, dy)).toBe(null);
  }
});
