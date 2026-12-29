import { expect, test, vi } from 'vitest';
import { soundBetween } from './sounds';

vi.mock('./api');

const START = 'rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2';

test('captura, lance comum e posição igual', () => {
  const captured = 'rnbqkbnr/ppp1pppp/8/3P4/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 2';
  const pushed = 'rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 2';
  expect(soundBetween(START, captured)).toBe('capture');
  expect(soundBetween(START, pushed)).toBe('move');
  expect(soundBetween(START, START.replace('0 2', '5 9'))).toBeNull();
});

test('voltar uma captura e pular vários lances soam como um lance comum', () => {
  const captured = 'rnbqkbnr/ppp1pppp/8/3P4/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 2';
  expect(soundBetween(captured, START)).toBe('move');
  expect(soundBetween(START, '4k3/8/8/8/8/8/8/4K3 w - - 0 40')).toBe('move');
});
