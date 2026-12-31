import { expect, test, vi } from 'vitest';
import type { Move } from './api';
import { soundBetween } from './sounds';

vi.mock('./api');

const START = 'rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2';
const CAPTURED = 'rnbqkbnr/ppp1pppp/8/3P4/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 2';

const move = (details: Partial<Move> = {}) => ({ check: false, mate: false, promotion: null, castling: null, ...details }) as Move;

test('captura, lance comum e posição igual', () => {
  const pushed = 'rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 2';
  expect(soundBetween(START, CAPTURED, move())).toBe('capture');
  expect(soundBetween(START, pushed, move())).toBe('move');
  expect(soundBetween(START, START.replace('0 2', '5 9'), move())).toBeNull();
});

test('voltar uma captura e pular vários lances soam como um lance comum', () => {
  expect(soundBetween(CAPTURED, START, move())).toBe('move');
  expect(soundBetween(START, '4k3/8/8/8/8/8/8/4K3 w - - 0 40', move())).toBe('move');
});

test('um lance toca um som só: xeque, promoção, roque, captura e lance, nesta ordem', () => {
  const before = '3r1k2/2P5/8/8/8/8/8/4K2R w K - 0 40';
  const captured = '3Q1k2/8/8/8/8/8/8/4K2R b K - 0 40';
  const promoted = '2Qr1k2/8/8/8/8/8/8/4K2R b K - 0 40';
  const castled = '3r1k2/2P5/8/8/8/8/8/5RK1 b - - 1 40';
  expect(soundBetween(before, captured, move({ promotion: 'queen', check: true }))).toBe('check');
  expect(soundBetween(before, captured, move({ promotion: 'queen' }))).toBe('promote');
  expect(soundBetween(before, promoted, move({ promotion: 'queen' }))).toBe('promote');
  expect(soundBetween(before, castled, move({ castling: 'short', check: true }))).toBe('check');
  expect(soundBetween(before, castled, move({ castling: 'short' }))).toBe('castle');
  expect(soundBetween(before, captured, move())).toBe('capture');
  expect(soundBetween(before, captured, move({ mate: true }))).toBe('check');
});

test('voltar, pular ou trocar de linha não toca o som especial do lance', () => {
  const check = move({ check: true });
  // A posição de trás também tem o lance que levou a ela.
  expect(soundBetween(CAPTURED, START, check)).toBe('move');
  expect(soundBetween(START, 'rnbqkbnr/ppp2ppp/4p3/3P4/8/8/PPPP1PPP/RNBQKBNR w KQkq - 0 3', check)).toBe('capture');
  expect(soundBetween(START, 'r1bqkbnr/1pp1pppp/p1n5/8/2B5/2N5/PPPP1PPP/R1BQK1NR b KQkq - 0 2', check)).not.toBe('check');
});
