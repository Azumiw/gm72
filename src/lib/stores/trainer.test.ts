import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import * as api from '../api';
import type { Judgement, Move, OpeningSummary, StudyView } from '../api';
import { coach } from './coach.svelte';
import { trainer } from './trainer.svelte';

vi.mock('../api');

const move = (uci: string) => ({ uci, san: uci, from: uci.slice(0, 2), to: uci.slice(2) }) as Move;

/** O que vem depois de cada linha: quem joga e o lance. */
const LINE: Record<string, { mine: boolean; uci: string }> = {
  'e2e4 d7d5': { mine: false, uci: 'e4d5' },
  'e2e4 d7d5 e4d5': { mine: true, uci: 'd8d5' },
  'e2e4 d7d5 e4d5 d8d5': { mine: false, uci: 'b1c3' },
  'e2e4 d7d5 e4d5 d8d5 b1c3': { mine: true, uci: 'd5a5' },
};
/** Lances errados com explicação escrita. */
const EXPLAINED = 'e2e4 d7d5 e4d5 g8f6';

function view(moves: string[]): StudyView {
  const line = moves.join(' ');
  const following = LINE[line];
  const known = following || line === EXPLAINED || line.endsWith('d5a5');
  const position = { fen: line, turn: 'black', check: false, destinations: {}, evaluation: null };
  const next = following ? [{ move: move(following.uci), mine: following.mine }] : [];
  return { moves: moves.map(move), position, comment: known ? {} : null, instead: [], next } as unknown as StudyView;
}

const line = () => trainer.view?.moves.map((played) => played.uci).join(' ');

beforeEach(async () => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  coach.openings = [{ id: 'x', start: ['e2e4', 'd7d5'] } as OpeningSummary];
  vi.mocked(api.studyPosition).mockImplementation(async (_opening, _side, moves) => view(moves));
  vi.mocked(api.trainingReply).mockImplementation(async (_opening, _side, moves) => LINE[moves.join(' ')]!.uci);
  vi.mocked(api.tryMove).mockImplementation(async (_fen, _moves, from, to) => ({ kind: 'played', uci: from + to }) as never);
  vi.mocked(api.cancelAnalysis).mockResolvedValue(undefined as never);
  void trainer.start('x', 'black');
  await vi.runAllTimersAsync();
});

afterEach(() => vi.useRealTimers());

async function play(from: string, to: string) {
  void trainer.movePiece(from, to);
  await vi.runAllTimersAsync();
}

test('o adversário joga primeiro e a pessoa segue até o fim da linha', async () => {
  expect(line()).toBe('e2e4 d7d5 e4d5');
  expect(trainer.phase).toBe('mine');
  await play('d8', 'd5');
  expect(line()).toBe('e2e4 d7d5 e4d5 d8d5 b1c3');
  await play('d5', 'a5');
  expect(trainer.phase).toBe('done');
  expect([trainer.hits, trainer.total]).toEqual([2, 2]);
});

test('um erro é explicado, perguntado de novo e não conta como acerto', async () => {
  await play('g8', 'f6');
  expect(trainer.phase).toBe('wrong');
  expect(line()).toBe(EXPLAINED);
  await play('d8', 'd5');
  expect(line()).toBe(EXPLAINED);
  trainer.tryAgain();
  expect(line()).toBe('e2e4 d7d5 e4d5');
  await play('g8', 'f6');
  trainer.tryAgain();
  await play('d8', 'd5');
  expect([trainer.hits, trainer.total]).toEqual([0, 1]);
  expect(trainer.missed.map((missed) => missed.uci)).toEqual(['d8d5']);
});

test('pedir dica também não conta como acerto', async () => {
  trainer.showHint();
  expect(trainer.hint).toBe(1);
  await play('d8', 'd5');
  expect([trainer.hits, trainer.total]).toEqual([0, 1]);
  expect(trainer.hint).toBe(0);
});

test('um lance sem explicação é julgado pelo Stockfish', async () => {
  const judgement = { verdict: 'good', evaluation: { depth: 9 }, reply: null, better: null } as unknown as Judgement;
  vi.mocked(api.judgeMove).mockResolvedValue(judgement);
  await play('c7', 'c6');
  expect(trainer.judgement).toEqual(judgement);
  expect(trainer.phase).toBe('wrong');
});

test('sair enquanto o adversário pensa descarta a resposta dele', async () => {
  void trainer.movePiece('d8', 'd5');
  await vi.advanceTimersByTimeAsync(100);
  expect(trainer.phase).toBe('theirs');
  trainer.leave();
  await vi.runAllTimersAsync();
  expect(trainer.current).toBeNull();
});

test('ver um lance da explicação não muda o treino', async () => {
  await play('g8', 'f6');
  await trainer.showMention(trainer.attempt!, ['g8f6', 'd2d4']);
  expect(line()).toBe('e2e4 d7d5 e4d5 g8f6 d2d4');
  trainer.backFromPeek();
  expect(line()).toBe(EXPLAINED);
  expect(trainer.phase).toBe('wrong');
});

test('o fim do treino salva cada resposta uma vez', async () => {
  trainer.showHint();
  await play('d8', 'd5');
  expect(api.saveTraining).not.toHaveBeenCalled();
  await play('d5', 'a5');
  const answers = [
    { line: ['e2e4', 'd7d5', 'e4d5'], first_try: false },
    { line: ['e2e4', 'd7d5', 'e4d5', 'd8d5', 'b1c3'], first_try: true },
  ];
  expect(vi.mocked(api.saveTraining).mock.calls).toEqual([['x', 'black', 'beginner', false, answers]]);
});

test('a revisão começa na posição pedida e é salva como revisão', async () => {
  const from = ['e2e4', 'd7d5', 'e4d5', 'd8d5', 'b1c3'];
  void trainer.start('x', 'black', from);
  await vi.runAllTimersAsync();
  expect(line()).toBe(from.join(' '));
  expect(trainer.phase).toBe('mine');
  await play('d5', 'a5');
  expect(api.saveTraining).toHaveBeenCalledWith('x', 'black', 'beginner', true, [{ line: from, first_try: true }]);
});

test('sair antes do fim não salva o treino', async () => {
  await play('d8', 'd5');
  trainer.leave();
  await vi.runAllTimersAsync();
  expect(api.saveTraining).not.toHaveBeenCalled();
});

test('se não der para salvar, o fim do treino aparece com o aviso', async () => {
  vi.mocked(api.saveTraining).mockRejectedValueOnce({ code: 'progress_failed' });
  await play('d8', 'd5');
  await play('d5', 'a5');
  expect(trainer.phase).toBe('done');
  expect(trainer.error?.code).toBe('progress_failed');
});
