import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import * as api from '../api';
import type { Move, PlayEnd, PlayView } from '../api';
import { analysis } from './analysis.svelte';
import { app } from './app.svelte';
import { clock } from './clock.svelte';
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
  play.leave();
  analysis.progress = null;
  vi.mocked(api.playPosition).mockImplementation(async (moves) => view(moves));
  vi.mocked(api.opponentMove).mockResolvedValue('e4d5');
  vi.mocked(api.tryMove).mockImplementation(async (_fen, _moves, from, to) => ({ kind: 'played', uci: from + to }) as never);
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
  expect([line(), play.phase, play.canMove]).toEqual(['e2e4 d7d5', 'mine', false]);
  play.step(-9);
  await vi.runAllTimersAsync();
  expect(play.view?.moves).toHaveLength(0);
  await play.look(4);
  play.step(1);
  await vi.runAllTimersAsync();
  expect([line(), play.peek, play.canMove]).toEqual(['e2e4 d7d5 e4d5 d8d5 b1c3', null, true]);
});

test('joga também durante uma análise', async () => {
  analysis.progress = { done: 0, total: 10 };
  await begin();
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
  const [moves, , , white, black] = vi.mocked(api.gamePgn).mock.calls[0]!;
  expect(moves).toHaveLength(4);
  expect(white).toContain('Stockfish');
  expect(black).not.toContain('Stockfish');
  expect(opened).toHaveBeenCalledWith({ pgn: 'pgn' });
  expect(app.tab).toBe('game');
});

/** Uma partida nova de brancas, com 60 segundos e 2 por lance. */
async function timed(color: 'white' | 'black' = 'white') {
  play.leave();
  await play.prepareNew();
  play.choose(color);
  play.clockChoice = { initial: 60, increment: 2 };
  vi.mocked(api.thinkTime).mockResolvedValue(5000);
  vi.mocked(api.outOfTime).mockImplementation(async (_moves, loser) => ({ reason: 'time', winner: loser === 'white' ? 'black' : 'white' }));
  await play.begin();
}

test('o relógio começa depois do primeiro lance das brancas e desconta de cada lado', async () => {
  await timed();
  await vi.advanceTimersByTimeAsync(30_000);
  expect([clock.running, clock.shown('white')]).toEqual([null, 60_000]);
  // Um lance que demora a sair do PC não gasta mais do que o tempo imitado.
  vi.mocked(api.opponentMove).mockImplementationOnce(() => new Promise((done) => setTimeout(() => done('e7e5'), 9000)));
  void play.movePiece('e2', 'e4');
  await vi.advanceTimersByTimeAsync(8000);
  expect([clock.running, clock.shown('black')]).toEqual(['black', 55_000]);
  await vi.advanceTimersByTimeAsync(1000);
  expect([clock.running, clock.left.black]).toEqual(['white', 57_000]);
  await vi.advanceTimersByTimeAsync(10_000);
  expect(clock.shown('white')).toBe(50_000);
  // Olhar um lance antigo não para o tempo.
  play.step(-1);
  await vi.advanceTimersByTimeAsync(10_000);
  expect([clock.shown('white'), play.canTakeBack]).toEqual([40_000, false]);
  play.backFromPeek();
  void play.movePiece('g1', 'f3');
  await vi.advanceTimersByTimeAsync(1);
  expect(clock.left.white).toBe(42_000);
});

test('de pretas, o primeiro lance do Stockfish não gasta tempo', async () => {
  void timed('black');
  await vi.advanceTimersByTimeAsync(1000);
  expect([clock.left.white, clock.running]).toEqual([60_000, 'black']);
});

test('quem fica sem tempo perde, e o Stockfish também pode ficar', async () => {
  await timed();
  void play.movePiece('e2', 'e4');
  await vi.advanceTimersByTimeAsync(5001);
  await vi.advanceTimersByTimeAsync(60_200);
  expect([play.phase, play.end, clock.running]).toEqual(['over', { reason: 'time', winner: 'black' }, null]);

  await timed();
  vi.mocked(api.thinkTime).mockResolvedValue(60_000);
  void play.movePiece('e2', 'e4');
  await vi.advanceTimersByTimeAsync(60_200);
  expect([play.end?.winner, clock.left.black]).toEqual(['white', 0]);
});

test('um lance recusado e a escolha da promoção continuam gastando tempo', async () => {
  await timed();
  void play.movePiece('e2', 'e4');
  await vi.advanceTimersByTimeAsync(5001);
  vi.mocked(api.tryMove).mockResolvedValueOnce({ kind: 'promotion_needed' } as never);
  void play.movePiece('a7', 'a8');
  await vi.advanceTimersByTimeAsync(4000);
  expect([play.promotion, clock.running]).toEqual([{ from: 'a7', to: 'a8' }, 'white']);
  expect(clock.shown('white')).toBeLessThanOrEqual(56_100);
});

test('desistir ou sair para o relógio', async () => {
  for (const stop of [() => play.resign(), () => play.leave()]) {
    await timed();
    void play.movePiece('e2', 'e4');
    await vi.advanceTimersByTimeAsync(6000);
    stop();
    expect(clock.running).toBeNull();
  }
});

test('desistir antes de qualquer lance não oferece a análise', async () => {
  await timed();
  play.resign();
  expect([play.phase, play.canAnalyze]).toEqual(['over', false]);
});

test('outra partida pedida pela aula espera a resposta', async () => {
  await timed();
  play.strength = 'beginner';
  void play.movePiece('e2', 'e4');
  await vi.advanceTimersByTimeAsync(5001);
  await play.prepare(START, 'black', 'hard');
  expect([play.phase, play.strength, play.pending?.strength]).toEqual(['mine', 'beginner', 'hard']);
  await play.replace();
  expect([play.phase, play.fromLesson, play.strength, clock.running, line()]).toEqual(['setup', true, 'hard', null, 'e2e4 d7d5']);
  await begin();
  expect(play.clock).toBeNull();
  play.leave();
  expect(app.tab).toBe('openings');
});
