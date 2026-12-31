import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import * as api from '../api';
import type { Judgement, Lesson, Move, StudyView, Verdict } from '../api';
import { guided } from './guided.svelte';
import { listen, listenAgain, played, playedNames } from './heardSounds';

vi.mock('../api');

const move = (uci: string) => ({ uci, san: uci, from: uci.slice(0, 2), to: uci.slice(2) }) as Move;
const text = { pt: '', en: '' };

/** Lances com opinião no material. Os outros dependem do Stockfish. */
const KNOWN: Record<string, Verdict> = { d5c6: 'trap', d5d8: 'good', g8f6: 'good' };

function view(line: string): StudyView {
  const moves = line.split(' ').map(move);
  const verdict = KNOWN[moves.at(-1)!.uci];
  const position = { fen: line, turn: 'white', check: false, destinations: {}, evaluation: null };
  return { moves, position, name: null, comment: null, choice: verdict ? { verdict } : null, instead: [], next: [] } as unknown as StudyView;
}

const START = 'e2e4 d7d5';
const LINE = ['e4d5', 'd8d5', 'b1c3', 'd5a5'];
const after = (count: number) => [START, ...LINE.slice(0, count)].join(' ');

const lesson = {
  opening: 'x', side: 'black', chapter: 'main', name: text, steps: [], start_ply: 0,
  guided: {
    goal: text, tasks: [], new_from: 0, watch: true, start: view(START),
    moves: LINE.map((_, index) => ({ view: view(after(index + 1)), mine: index % 2 === 1, say: text, task: null, hint: index % 2 === 1 ? text : null })),
    mistakes: [{ ply: 3, played: 'd5c6', view: view(`${after(3)} d5c6 f1b5`), text, arrows: [], squares: [] }],
    why: { ply: 1, question: text, options: [{ text, reply: text }, { text, reply: null }], right: text },
    surprises: [{ before: view(after(2)), asked: view(`${after(2)} d2d4`), answer: 'd5d4', after: view(`${after(2)} d2d4 d5d4`), question: text, result: text }],
  },
} as unknown as Lesson;

const line = () => guided.view?.moves.map((played) => played.uci).join(' ');
const settle = () => vi.runAllTimersAsync();
async function play(from: string, to: string) {
  void guided.movePiece(from, to);
  await settle();
}

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  vi.mocked(api.studyPosition).mockImplementation(async (_opening, _side, moves) => view(moves.join(' ')));
  vi.mocked(api.tryMove).mockImplementation(async (_fen, _moves, from, to) => ({ kind: 'played', uci: from + to }) as never);
  vi.mocked(api.cancelAnalysis).mockResolvedValue(undefined as never);
  vi.mocked(api.saveTraining).mockResolvedValue(undefined as never);
  vi.mocked(api.finishLesson).mockResolvedValue(undefined as never);
});
afterEach(() => vi.useRealTimers());

test('com ajuda, a pessoa joga todos os lances dela e responde ao porquê uma vez', async () => {
  guided.begin(lesson, 'help');
  await settle();
  expect(line()).toBe(after(1));
  await play('d8', 'd5');
  expect(guided.phase).toBe('why');
  guided.answerWhy(0);
  expect(guided.phase).toBe('why');
  expect(guided.rejected).toEqual([0]);
  guided.answerWhy(1);
  await settle();
  expect([guided.phase, line()]).toEqual(['because', after(2)]);
  guided.resume();
  await settle();
  expect(line()).toBe(after(3));
  await play('d5', 'a5');
  expect(guided.phase).toBe('done');
  expect(api.saveTraining).not.toHaveBeenCalled();
  expect(api.finishLesson).not.toHaveBeenCalled();
});

test('a dica vai do que mudou até o lance, e só o lance conta como mostrado', async () => {
  guided.begin(lesson, 'help');
  await settle();
  guided.showHint();
  guided.showHint();
  expect([guided.hint, guided.revealed]).toEqual([2, 0]);
  guided.showHint();
  guided.showHint();
  expect([guided.hint, guided.revealed]).toEqual([3, 1]);
});

test('sozinho, o que se errou é salvo para rever e volta uma vez', async () => {
  guided.begin(lesson, 'alone');
  await settle();
  await play('d8', 'd5');
  expect(guided.phase).toBe('mine');
  await play('d5', 'c6');
  expect(guided.attempt?.kind).toBe('bad');
  expect(line()).toBe(`${after(3)} d5c6 f1b5`);
  expect(guided.hint).toBe(0);
  guided.tryAgain();
  await play('d5', 'a5');
  expect(vi.mocked(api.saveTraining).mock.calls).toEqual([
    ['x', 'black', 'beginner', true, [
      { line: after(1).split(' '), first_try: true },
      { line: after(3).split(' '), first_try: false },
    ]],
  ]);
  expect(api.finishLesson).toHaveBeenCalledOnce();
  expect([guided.retrying, line()]).toEqual([0, after(3)]);
  await play('d5', 'a5');
  expect([guided.retrying, guided.phase, line()]).toEqual([null, 'done', after(4)]);
  expect(api.saveTraining).toHaveBeenCalledOnce();
});

test('um erro antes de a abertura estar definida volta, mas não vai para rever', async () => {
  guided.begin({ ...lesson, start_ply: 3 }, 'alone');
  await settle();
  guided.showHint();
  await play('d8', 'd5');
  await play('d5', 'a5');
  expect(vi.mocked(api.saveTraining).mock.calls[0]![4]).toEqual([{ line: after(3).split(' '), first_try: true }]);
  expect([guided.missed, guided.toReview, guided.retrying]).toEqual([[1], 0, 0]);
});

test('uma aula quase igual pula o "Assistir" e explica só os lances novos', async () => {
  guided.begin({ ...lesson, guided: { ...lesson.guided!, watch: false, new_from: 2 } });
  expect(guided.parts).toEqual(['goal', 'help', 'alone', 'surprise', 'play']);
  guided.goTo('help');
  await settle();
  await play('d8', 'd5');
  expect(guided.learned).toBeNull();
  guided.answerWhy(1);
  guided.resume();
  await settle();
  await play('d5', 'a5');
  expect(guided.learned).toBe(3);
});

test('uma aula parecida começa a assistir de onde ela se separa', () => {
  guided.begin({ ...lesson, guided: { ...lesson.guided!, new_from: 2 } }, 'watch');
  expect(guided.index).toBe(3);
  guided.watchPrevious();
  expect(guided.index).toBe(3);
});

test('a primeira aula do dia abre relembrando, e as respostas são salvas como revisão', async () => {
  const asked = (count: number, uci: string) => ({ ...view(after(count)), next: [{ mine: true, move: move(uci) }] }) as unknown as StudyView;
  guided.begin(lesson, undefined, [asked(1, 'd8d5'), asked(3, 'd5a5')]);
  expect([guided.part, guided.phase, line()]).toEqual(['review', 'mine', after(1)]);
  await play('d8', 'd5');
  expect(line()).toBe(after(3));
  guided.showHint();
  await play('d5', 'a5');
  expect(guided.part).toBe('goal');
  const answers = [{ line: after(1).split(' '), first_try: true }, { line: after(3).split(' '), first_try: false }];
  expect(api.saveTraining).toHaveBeenCalledWith('x', 'black', 'beginner', true, answers);
  expect(api.finishLesson).not.toHaveBeenCalled();
});

test('um lance bom fora da aula deixa tentar de novo e não é erro', async () => {
  guided.begin(lesson, 'alone');
  await settle();
  await play('g8', 'f6');
  expect(guided.attempt?.kind).toBe('other');
  guided.tryAgain();
  await play('d8', 'd5');
  await play('d5', 'a5');
  expect(guided.missed).toEqual([]);
  expect(vi.mocked(api.saveTraining).mock.calls[0]![4].every((answer) => answer.first_try)).toBe(true);
});

test('fora do material quem opina é o Stockfish, e sem ele não se acusa erro', async () => {
  vi.mocked(api.judgeMove).mockResolvedValueOnce({ verdict: 'blunder', evaluation: null } as unknown as Judgement);
  guided.begin(lesson, 'help');
  await settle();
  await play('h7', 'h5');
  expect([guided.attempt?.kind, guided.hint]).toEqual(['bad', 1]);
  guided.tryAgain();
  vi.mocked(api.judgeMove).mockRejectedValueOnce({ code: 'engine_failed' });
  vi.spyOn(console, 'error').mockImplementationOnce(() => {});
  await play('h7', 'h5');
  expect(guided.attempt?.kind).toBe('unknown');
});

test('no desvio, a pessoa responde movendo a peça', async () => {
  guided.begin(lesson, 'surprise');
  expect(line()).toBe(after(2));
  await settle();
  expect(line()).toBe(`${after(2)} d2d4`);
  await play('d5', 'd4');
  expect([guided.phase, line()]).toEqual(['done', `${after(2)} d2d4 d5d4`]);
});

test('ao assistir, o próximo lance avança e outro só é olhado', async () => {
  guided.begin(lesson, 'watch');
  await play('d8', 'd5');
  expect(guided.index).toBe(2);
  await play('a2', 'a3');
  expect(guided.peek).not.toBeNull();
  guided.backFromPeek();
  expect(line()).toBe(after(2));
});

test('sair no meio descarta o lance que o adversário ia jogar', async () => {
  guided.begin(lesson, 'help');
  guided.leave();
  await settle();
  expect(guided.lesson).toBeNull();
  expect(guided.index).toBe(0);
});

test('com ajuda, cada resposta tem o seu som, e o fim da parte não é o fim da aula', async () => {
  listen();
  guided.begin(lesson, 'help');
  await settle();
  // O lance que o app joga sozinho e o pedido de dica não têm som de resposta.
  guided.showHint();
  expect(playedNames()).toEqual([]);
  listenAgain();
  await play('d8', 'd5');
  expect(played()).toEqual([{ sound: 'right', at: 150 }]);
  guided.answerWhy(0);
  guided.answerWhy(0);
  guided.answerWhy(1);
  guided.resume();
  await settle();
  await play('d5', 'a5');
  expect(playedNames()).toEqual(['right', 'wrong', 'right', 'right']);
});

test('sozinho e sem erros, o último lance só tem o som de conclusão', async () => {
  listen();
  guided.begin(lesson, 'alone');
  await settle();
  await play('d8', 'd5');
  listenAgain();
  await play('d5', 'a5');
  expect(played()).toEqual([{ sound: 'finished', at: 150 }]);
});

test('sozinho e com erro, a conclusão espera o lance refeito', async () => {
  listen();
  guided.begin(lesson, 'alone');
  await settle();
  await play('d8', 'd5');
  await play('d5', 'c6');
  guided.tryAgain();
  await play('d5', 'a5');
  expect(playedNames()).toEqual(['right', 'wrong', 'right']);
  await play('d5', 'a5');
  expect(playedNames()).toEqual(['right', 'wrong', 'right', 'finished']);
});

test('se o adversário joga por último, a conclusão vem depois do lance dele', async () => {
  listen();
  const moves = lesson.guided!.moves.slice(0, 3);
  guided.begin({ ...lesson, guided: { ...lesson.guided!, moves } }, 'alone');
  await settle();
  listenAgain();
  await play('d8', 'd5');
  expect(played()).toEqual([{ sound: 'right', at: 150 }, { sound: 'finished', at: 950 }]);
});

test('lance bom fora da aula, impreciso ou sem opinião não toca o som de erro', async () => {
  listen();
  guided.begin(lesson, 'alone');
  await settle();
  await play('g8', 'f6');
  guided.tryAgain();
  vi.mocked(api.judgeMove).mockResolvedValueOnce({ verdict: 'inaccuracy', evaluation: null } as unknown as Judgement);
  await play('h7', 'h5');
  expect(guided.attempt?.kind).toBe('bad');
  guided.tryAgain();
  vi.mocked(api.judgeMove).mockRejectedValueOnce({ code: 'engine_failed' });
  vi.spyOn(console, 'error').mockImplementationOnce(() => {});
  await play('h7', 'h5');
  expect(playedNames()).toEqual([]);
  guided.tryAgain();
  vi.mocked(api.judgeMove).mockResolvedValueOnce({ verdict: 'mistake', evaluation: null } as unknown as Judgement);
  await play('h7', 'h5');
  expect(playedNames()).toEqual(['wrong']);
});

test('Relembrar e o desvio têm som de acerto; Assistir, não', async () => {
  listen();
  guided.begin(lesson, undefined, [{ ...view(after(1)), next: [{ mine: true, move: move('d8d5') }] } as unknown as StudyView]);
  await play('d8', 'd5');
  expect(playedNames()).toEqual(['right']);
  guided.goTo('surprise');
  await settle();
  await play('d5', 'd4');
  expect(playedNames().filter((sound) => sound === 'right')).toHaveLength(2);
  listenAgain();
  guided.goTo('watch');
  await play('d8', 'd5');
  expect(playedNames()).toEqual([]);
});
