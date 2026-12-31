import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import * as api from '../api';
import type { Move, PlayEnd, PlayView } from '../api';
import { analysis } from './analysis.svelte';
import { app } from './app.svelte';
import { play } from './play.svelte';

vi.mock('../api');

const START = ['e2e4', 'd7d5'];
let end: PlayEnd | null = null;

function view(moves: string[]): PlayView {
  const described = moves.map((uci, index) => ({ uci, black: index % 2 === 1 }) as Move);
  const position = { fen: moves.join(' '), turn: moves.length % 2 ? 'black' : 'white', check: false, destinations: {}, evaluation: null };
  return { moves: described, position, end } as PlayView;
}

const line = () => play.view?.moves.map((move) => move.uci).join(' ');

beforeEach(async () => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  end = null;
  analysis.progress = null;
  vi.mocked(api.playPosition).mockImplementation(async (moves) => view(moves));
  vi.mocked(api.opponentMove).mockResolvedValue('e4d5');
  vi.mocked(api.tryMove).mockImplementation(async (_fen, _moves, from, to) => ({ kind: 'played', uci: from + to }) as never);
  vi.mocked(api.cancelAnalysis).mockResolvedValue(undefined as never);
  await play.prepare(START, 'black');
});

afterEach(() => vi.useRealTimers());

async function begin() {
  void play.begin();
  await vi.runAllTimersAsync();
}

test('espera a escolha do nível e o adversário joga quando é a vez dele', async () => {
  expect(play.phase).toBe('setup');
  expect(api.opponentMove).not.toHaveBeenCalled();
  play.strength = 'hard';
  await begin();
  expect(api.opponentMove).toHaveBeenCalledWith(START, 'hard');
  expect([line(), play.phase]).toEqual(['e2e4 d7d5 e4d5', 'mine']);
});

test('voltar um lance desfaz o da pessoa e a resposta, sem passar do começo', async () => {
  await begin();
  expect(play.canTakeBack).toBe(false);
  vi.mocked(api.opponentMove).mockResolvedValue('b1c3');
  void play.movePiece('d8', 'd5');
  await vi.runAllTimersAsync();
  expect(line()).toBe('e2e4 d7d5 e4d5 d8d5 b1c3');
  await play.takeBack();
  expect([line(), play.phase, play.canTakeBack]).toEqual(['e2e4 d7d5 e4d5', 'mine', false]);
});

test('voltar enquanto o adversário pensa descarta a resposta atrasada', async () => {
  await begin();
  void play.movePiece('d8', 'd5');
  await vi.advanceTimersByTimeAsync(10);
  expect(play.phase).toBe('theirs');
  void play.takeBack();
  await vi.runAllTimersAsync();
  expect([line(), play.phase]).toEqual(['e2e4 d7d5 e4d5', 'mine']);
});

test('a promoção por pre-move vira dama sem perguntar', async () => {
  await begin();
  vi.mocked(api.tryMove).mockResolvedValueOnce({ kind: 'promotion_needed' } as never);
  void play.movePiece('a2', 'a1', null, true);
  await vi.runAllTimersAsync();
  expect(play.promotion).toBeNull();
  expect(vi.mocked(api.tryMove).mock.calls.map((call) => call[4])).toEqual([null, 'q']);
});

test('rever um lance antigo não interrompe o adversário', async () => {
  await begin();
  vi.mocked(api.opponentMove).mockResolvedValue('b1c3');
  void play.movePiece('d8', 'd5');
  await vi.advanceTimersByTimeAsync(10);
  play.step(-1);
  await vi.advanceTimersByTimeAsync(10);
  play.step(-1);
  await vi.runAllTimersAsync();
  expect(api.cancelAnalysis).not.toHaveBeenCalled();
  expect([line(), play.phase, play.canMove]).toEqual(['e2e4 d7d5', 'mine', false]);
  play.step(-9);
  await vi.runAllTimersAsync();
  expect(play.view?.moves).toHaveLength(0);
  await play.look(4);
  play.step(1);
  await vi.runAllTimersAsync();
  expect([line(), play.peek, play.canMove]).toEqual(['e2e4 d7d5 e4d5 d8d5 b1c3', null, true]);
});

test('a análise de outra partida vem primeiro, e o jogo continua depois dela', async () => {
  analysis.progress = { done: 0, total: 10 };
  await begin();
  expect([play.phase, play.waiting]).toEqual(['theirs', true]);
  expect(api.opponentMove).not.toHaveBeenCalled();
  analysis.progress = null;
  void play.resume();
  await vi.runAllTimersAsync();
  expect([play.phase, play.waiting]).toEqual(['mine', false]);
});

test('um erro do Stockfish não trava a partida', async () => {
  vi.mocked(api.opponentMove).mockRejectedValueOnce({ code: 'engine_died' });
  await begin();
  expect([play.waiting, play.error?.code]).toEqual([true, 'engine_died']);
  void play.resume();
  await vi.runAllTimersAsync();
  expect([play.phase, play.error]).toEqual(['mine', null]);
});

test('acaba no mate ou na desistência, e a partida vai para a análise', async () => {
  await begin();
  play.resign();
  expect([play.phase, play.end]).toEqual(['over', { reason: 'resignation', winner: 'white' }]);
  await begin();
  end = { reason: 'checkmate', winner: 'black' };
  void play.movePiece('d8', 'd5');
  await vi.runAllTimersAsync();
  expect([play.phase, play.end]).toEqual(['over', end]);

  vi.mocked(api.gamePgn).mockResolvedValue('pgn');
  const opened = vi.spyOn(analysis, 'open').mockResolvedValue();
  await play.analyze();
  const [moves, , white, black] = vi.mocked(api.gamePgn).mock.calls[0]!;
  expect(moves).toHaveLength(4);
  expect(white).toContain('Stockfish');
  expect(black).not.toContain('Stockfish');
  expect(opened).toHaveBeenCalledWith({ pgn: 'pgn' });
  expect(app.tab).toBe('game');
});
