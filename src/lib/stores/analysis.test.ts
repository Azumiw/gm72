import { beforeEach, expect, test, vi } from 'vitest';
import * as api from '../api';
import type { Game, OpenedGame, Position } from '../api';
import { analysis } from './analysis.svelte';

vi.mock('../api');

const position: Position = { fen: '', turn: 'white', check: false, destinations: {}, evaluation: null };
const move = { san: 'e4', uci: 'e2e4', from: 'e2', to: 'e4', number: 1, black: false, class: null, piece: 'pawn', captured: null, promotion: null, castling: null, check: false, mate: false, ambiguous: false } as const;
const evaluation = { score: { kind: 'cp', value: 20 }, white_win_percent: 52, situation: { level: 'balanced', white: true }, depth: 9, lines: [] } as const;

function opened(): OpenedGame {
  const game = { pgn: 'x', start_fen: null, positions: [position, position], moves: [move], summary: {} };
  return { game: game as unknown as Game, history_id: 1, quality: 'normal', you: null, warning: null };
}

let calls: string[];

beforeEach(async () => {
  calls = [];
  vi.mocked(api.cancelAnalysis).mockImplementation(async () => {
    // Um cancelamento lento é o que revelaria a corrida.
    await new Promise((resolve) => setTimeout(resolve, 20));
    calls.push('cancelado');
  });
  vi.mocked(api.openFromHistory).mockImplementation(async () => opened());
  vi.mocked(api.describeLine).mockImplementation(async () => ({ moves: [move], positions: [position, position] }));
  vi.mocked(api.evaluateLine).mockImplementation(async () => (calls.push('avaliou'), { ...evaluation, lines: [] }));
  vi.mocked(api.analyzeGame).mockImplementation(async () => (calls.push('analisou'), opened()));
  await analysis.openFromHistory(1);
  calls = [];
});

test('reanalisar ao sair da linha de teste espera o cancelamento terminar', async () => {
  await analysis.showEngineLine([move], 1);
  expect(analysis.testLine).not.toBeNull();
  await analysis.analyze('fast');
  expect(analysis.testLine).toBeNull();
  expect(analysis.isAnalyzing).toBe(false);
  expect(calls).toEqual(['avaliou', 'cancelado', 'analisou']);
});

test('uma avaliação que chega atrasada é descartada', async () => {
  let finish = () => {};
  vi.mocked(api.evaluateLine).mockImplementation(
    () => new Promise((resolve) => (finish = () => resolve({ ...evaluation, lines: [] }))),
  );
  const showing = analysis.showEngineLine([move], 1);
  await vi.waitFor(() => expect(api.evaluateLine).toHaveBeenCalled());
  await new Promise((resolve) => setTimeout(resolve, 5));
  analysis.backToGame();
  finish();
  await showing;
  expect(analysis.testLine).toBeNull();
  expect(analysis.position?.evaluation).toBeNull();
});

test('o tabuleiro abre do lado da pessoa, e o giro não passa para a partida seguinte', async () => {
  vi.mocked(api.openFromHistory).mockResolvedValueOnce({ ...opened(), you: 'black' });
  await analysis.openFromHistory(2);
  expect(analysis.flipped).toBe(true);
  await analysis.openFromHistory(1);
  expect(analysis.flipped).toBe(false);
  analysis.flipped = true;
  await analysis.analyze('fast');
  expect(analysis.flipped).toBe(true);
});

test('a linha de teste não muda a partida', async () => {
  const before = analysis.game;
  await analysis.showEngineLine([move], 1);
  expect(analysis.position?.evaluation).toEqual(evaluation);
  analysis.previous();
  expect(analysis.game).toBe(before);
  expect(analysis.ply).toBe(0);
});
