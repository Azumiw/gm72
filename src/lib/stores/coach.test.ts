import { beforeEach, expect, test, vi } from 'vitest';
import * as api from '../api';
import type { Judgement, Lesson, LessonStep, Move, StudyView } from '../api';
import { analysis } from './analysis.svelte';
import { coach } from './coach.svelte';

vi.mock('../api');

const move = (uci: string) => ({ uci, san: uci, from: uci.slice(0, 2), to: uci.slice(2) }) as Move;

/** Uma posição com os lances dados e, se houver, o próximo do material. */
function view(line: string, next: string[] = [], explained = true): StudyView {
  const moves = line.split(' ').map(move);
  const choices = next.map((uci) => ({ move: move(uci), mine: true, verdict: 'taught', beginners: 0.5, club: 0.5 }));
  const position = { fen: line, turn: 'white', check: false, destinations: {}, evaluation: null };
  return { moves, position, name: null, comment: explained ? {} : null, choice: null, instead: [], next: choices } as unknown as StudyView;
}

const text = { pt: '', en: '' };
const steps = [
  { kind: 'intro', text: [], view: view('e2e4 d7d5') },
  { kind: 'move', view: view('e2e4 d7d5 e4d5') },
  { kind: 'ask', question: text, answer: 'd8d5', view: view('e2e4 d7d5 e4d5') },
  { kind: 'move', view: view('e2e4 d7d5 e4d5 d8d5') },
  { kind: 'detour', entry: {}, base: 3, view: view('e2e4 d7d5 e4d5 g8f6') },
  { kind: 'detour', entry: {}, base: 3, view: view('e2e4 d7d5 e4d5 g8f6 d2d4') },
  { kind: 'back', view: view('e2e4 d7d5 e4d5 d8d5') },
  { kind: 'move', view: view('e2e4 d7d5 e4d5 d8d5 b1c3') },
] as unknown as LessonStep[];

const line = () => coach.view?.moves.map((played) => played.uci).join(' ');
const settled = () => new Promise((resolve) => setTimeout(resolve, 5));

beforeEach(async () => {
  vi.clearAllMocks();
  const lesson: Lesson = { opening: 'x', side: 'black', chapter: 'main', name: text, steps, start_ply: 2, guided: null };
  vi.mocked(api.openLesson).mockResolvedValue(lesson);
  vi.mocked(api.cancelAnalysis).mockResolvedValue(undefined as never);
  vi.mocked(api.studyPosition).mockImplementation(async (_opening, _side, moves) => view(moves.join(' ')));
  vi.mocked(api.tryMove).mockImplementation(async (_fen, _moves, from, to) => ({ kind: 'played', uci: from + to }) as never);
  await coach.open('x', 'main');
});

test('jogar o próximo lance da aula avança nela', async () => {
  await coach.movePiece('e4', 'd5');
  expect(coach.step).toBe(1);
  expect(coach.branch).toBeNull();
});

test('acertar a pergunta avança e avisa', async () => {
  coach.goTo(2);
  await coach.movePiece('d8', 'd5');
  expect(coach.step).toBe(3);
  expect(coach.solved).toBe(true);
  coach.next();
  expect(coach.solved).toBe(false);
});

test('errar a pergunta explica o lance e volta para a mesma pergunta', async () => {
  coach.goTo(2);
  await coach.movePiece('g8', 'f6');
  await settled();
  expect(coach.branch?.answer).toBe(true);
  expect(line()).toBe('e2e4 d7d5 e4d5 g8f6');
  coach.toMainLine();
  expect(coach.current?.kind).toBe('ask');
  expect(coach.isAside).toBe(false);
});

test('sair do desvio da aula volta ao lance em que ele começou', () => {
  coach.goTo(4);
  expect(coach.isAside).toBe(true);
  coach.toMainLine();
  expect(coach.current?.kind).toBe('back');
});

test('um lance que a aula explica usa o texto da aula', async () => {
  vi.mocked(api.studyPosition).mockImplementation(async (_opening, _side, moves) => view(moves.join(' '), [], false));
  coach.goTo(4);
  coach.showNext('d2d4');
  await settled();
  expect(coach.view?.comment).not.toBeNull();
  expect(api.judgeMove).not.toHaveBeenCalled();
});

test('no fim do desvio, próximo volta para a linha principal', async () => {
  coach.goTo(3);
  coach.showInstead('g8f6');
  await settled();
  expect(coach.branch).not.toBeNull();
  coach.next();
  expect(coach.branch).toBeNull();
  expect(coach.step).toBe(3);
});

test('voltar dentro do desvio chega ao ponto de onde ele saiu', async () => {
  coach.goTo(3);
  coach.showMention(['g8f6', 'd2d4']);
  await settled();
  expect(line()).toBe('e2e4 d7d5 e4d5 g8f6 d2d4');
  coach.previous();
  await settled();
  expect(line()).toBe('e2e4 d7d5 e4d5 g8f6');
  coach.previous();
  await settled();
  expect(coach.branch).toBeNull();
  expect(coach.step).toBe(3);
});

test('um lance fora do material é julgado pelo Stockfish', async () => {
  vi.mocked(api.studyPosition).mockImplementation(async (_opening, _side, moves) => view(moves.join(' '), [], false));
  const judgement = { verdict: 'mistake', evaluation: { depth: 9 }, reply: null, better: null } as unknown as Judgement;
  vi.mocked(api.judgeMove).mockResolvedValue(judgement);
  coach.showNext('h7h5');
  await settled();
  expect(coach.branch?.judgement).toEqual(judgement);
  expect(coach.view?.position.evaluation).toEqual({ depth: 9 });
  expect(coach.thinking).toBe(false);
});

test('uma resposta do Stockfish que chega atrasada é descartada', async () => {
  vi.mocked(api.studyPosition).mockImplementation(async (_opening, _side, moves) => view(moves.join(' '), [], false));
  let finish = (_value: Judgement) => {};
  vi.mocked(api.judgeMove).mockImplementation(() => new Promise((resolve) => (finish = resolve)));
  coach.showNext('h7h5');
  await settled();
  expect(coach.thinking).toBe(true);
  coach.toMainLine();
  expect(api.cancelAnalysis).toHaveBeenCalled();
  finish({} as Judgement);
  await settled();
  expect(coach.branch).toBeNull();
  expect(coach.thinking).toBe(false);
});

test('não interrompe a análise de uma partida', async () => {
  vi.mocked(api.studyPosition).mockImplementation(async (_opening, _side, moves) => view(moves.join(' '), [], false));
  const analyzing = vi.spyOn(analysis, 'isAnalyzing', 'get').mockReturnValue(true);
  coach.showNext('h7h5');
  await settled();
  expect(coach.engineBusy).toBe(true);
  expect(api.judgeMove).not.toHaveBeenCalled();
  coach.toMainLine();
  expect(api.cancelAnalysis).not.toHaveBeenCalled();
  analyzing.mockRestore();
});

test('a aula só conta como vista ao chegar ao fim passo a passo', () => {
  coach.goTo(steps.length - 1);
  expect(api.finishLesson).not.toHaveBeenCalled();
  coach.previous();
  coach.next();
  expect(vi.mocked(api.finishLesson).mock.calls).toEqual([['x', 'black', 'main']]);
});
