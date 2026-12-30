import { beforeAll, expect, test, vi } from 'vitest';
import type { EngineLine, Move } from './api';
import { setLanguage } from './i18n/index.svelte';
import { describeComparison, describeMove, describeSituation, openingResult } from './moveText';

beforeAll(() => {
  vi.stubGlobal('document', { documentElement: { lang: '' } });
  setLanguage('pt-BR');
});

function move(details: Partial<Move>): Move {
  return {
    san: '', uci: '', from: 'g1', to: 'f3', number: 1, black: false, piece: 'knight',
    captured: null, promotion: null, castling: null, check: false, mate: false, ambiguous: false, ...details,
  };
}

test('lances em palavras', () => {
  expect(describeMove(move({}))).toBe('Cavalo para f3');
  expect(describeMove(move({ from: 'b1', to: 'd2', ambiguous: true }))).toBe('Cavalo de b1 para d2');
  expect(describeMove(move({ piece: 'queen', captured: 'pawn', to: 'f7', check: true, mate: true }))).toBe(
    'Dama captura peão em f7, xeque-mate',
  );
  expect(describeMove(move({ piece: 'king', castling: 'short', check: true }))).toBe('Roque pequeno, com xeque');
  expect(describeMove(move({ piece: 'pawn', to: 'a8', promotion: 'queen' }))).toBe('Peão para a8 e vira dama');
});

test('a mensagem do fim depende de quem treinou', () => {
  expect(openingResult({ level: 'clear', white: false }, 'black')).toBe('clear');
  expect(openingResult({ level: 'clear', white: true }, 'black')).toBe('losing');
  expect(openingResult({ level: 'slight', white: true }, 'black')).toBe('behind');
  expect(openingResult({ level: 'balanced', white: true }, 'black')).toBe('balanced');
  expect(openingResult({ level: 'mate', white: true }, 'white')).toBe('winning');
});

test('situação e comparação em palavras', () => {
  expect(describeSituation({ level: 'slight', white: false }, 0)).toBe('Pretas um pouco melhor');
  expect(describeSituation({ level: 'mate', white: true }, 2)).toBe('Brancas dão mate em 2');
  const line = (details: Partial<EngineLine>): EngineLine => ({
    score: { kind: 'mate', value: -2 }, comparison: 'best', moves: [move({})], ...details,
  });
  expect(describeComparison(line({}))).toBe('Melhor lance: mate em 2');
  expect(describeComparison(line({ moves: [move({ mate: true })] }))).toBe('Melhor lance');
  expect(describeComparison(line({ comparison: 'gets_mated' }))).toBe('Leva mate em 2');
});
