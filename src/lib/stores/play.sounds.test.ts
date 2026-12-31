import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import * as api from '../api';
import type { Clock, Move, PlayEnd, PlayView } from '../api';
import { app } from './app.svelte';
import { heard, listen, listenAgain, sounds, volumes } from './heardSounds';
import { play } from './play.svelte';

vi.mock('../api');

/** Como a partida acaba quando chega a tantos lances. */
let ending: { count: number; end: PlayEnd } | null = null;

/** Cada lance anda uma peça uma casa: basta para o tabuleiro parecer mudar. */
function view(moves: string[]): PlayView {
  const turn = moves.length % 2 ? 'black' : 'white';
  const rows = ['k7', '8', '8', '8', '8', '8', '8', `${moves.length % 8 || ''}Q${7 - (moves.length % 8) || ''}`];
  const fen = `${rows.join('/')} ${turn[0]} - - 0 ${Math.floor(moves.length / 2) + 1}`;
  const position = { fen, turn, check: false, destinations: {}, evaluation: null };
  const end = ending && moves.length >= ending.count ? ending.end : null;
  return { moves: moves.map((uci, index) => ({ uci, black: index % 2 === 1 }) as Move), position, end } as PlayView;
}

beforeEach(() => {
  vi.useFakeTimers();
  vi.clearAllMocks();
  ending = null;
  play.leave();
  listen();
  app.tab = 'play';
  vi.mocked(api.playPosition).mockImplementation(async (moves) => view(moves));
  vi.mocked(api.opponentMove).mockResolvedValue('a7a6');
  vi.mocked(api.thinkTime).mockResolvedValue(1000);
  vi.mocked(api.saveSettings).mockImplementation(async (settings) => ({ settings }) as never);
  vi.mocked(api.tryMove).mockImplementation(async (_fen, _moves, from, to) => ({ kind: 'played', uci: from + to }) as never);
  vi.mocked(api.outOfTime).mockImplementation(async (_moves, loser) => ({ reason: 'time', winner: loser === 'white' ? 'black' : 'white' }));
});

afterEach(() => {
  play.leave();
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

const after = (time: number) => vi.advanceTimersByTimeAsync(time);

/** Uma partida de brancas, sem relógio ou com ele. */
async function begin(clock: Clock | null = null) {
  await play.prepareNew();
  play.choose('white');
  play.clockChoice = clock;
  await play.begin();
}
/** O lance da pessoa e a resposta, que demora um segundo. */
async function exchange() {
  void play.movePiece('d1', 'e1');
  await after(1100);
}

test('o começo toca uma vez, e jogar de novo também', async () => {
  await begin();
  expect(sounds()).toEqual(['start']);
  play.resign();
  await after(2000);
  await play.begin();
  expect(sounds()).toEqual(['start', 'loss', 'cala loss', 'start']);
});

test.each<[string, PlayEnd, string]>([
  ['mate dado por mim', { reason: 'checkmate', winner: 'white' }, 'win'],
  ['mate dado pelo Stockfish', { reason: 'checkmate', winner: 'black' }, 'loss'],
  ['empate', { reason: 'repetition', winner: null }, 'draw'],
])('%s: o resultado espera o som da peça', async (_name, end, sound) => {
  await begin();
  ending = { count: 1, end };
  listenAgain();
  void play.movePiece('d1', 'd8');
  await after(5000);
  // O som do lance é do tabuleiro, que não existe neste teste.
  expect(heard).toEqual([{ sound, at: 600 }]);
});

test('sair, ou começar outra partida, cancela o resultado que ia tocar', async () => {
  await begin();
  ending = { count: 1, end: { reason: 'checkmate', winner: 'white' } };
  void play.movePiece('d1', 'd8');
  await after(300);
  ending = null;
  await play.begin();
  await after(300);
  expect(sounds()).toEqual(['start', 'start']);
});

test('desistir e começar logo em seguida cala o resultado', async () => {
  await begin();
  play.resign();
  await after(200);
  await play.begin();
  expect(sounds()).toEqual(['start', 'loss', 'cala loss', 'start']);
});

test('o tempo acaba: um alerta, um tique por segundo e a derrota', async () => {
  await begin({ initial: 180, increment: 0 });
  await exchange();
  listenAgain();
  await after(200_000);
  expect(sounds()).toEqual(['low-time', 'tick', 'tick', 'tick', 'tick', 'tick', 'loss']);
  const [alert, ...rest] = heard.map(({ at }) => at);
  expect(Math.abs(alert! - 160_000)).toBeLessThanOrEqual(200);
  rest.forEach((at, index) => expect(Math.abs(at - (175_000 + index * 1000))).toBeLessThanOrEqual(200));
});

test('o tique para quando a pessoa joga, e o relógio do Stockfish não avisa', async () => {
  await begin({ initial: 180, increment: 0 });
  await exchange();
  await after(177_500);
  listenAgain();
  vi.mocked(api.thinkTime).mockResolvedValue(179_000);
  void play.movePiece('d1', 'e1');
  await after(178_000);
  expect(sounds()).toEqual([]);
});

test('o tempo do Stockfish acaba: vitória, sem alerta', async () => {
  await begin({ initial: 180, increment: 0 });
  vi.mocked(api.thinkTime).mockResolvedValue(500_000);
  listenAgain();
  void play.movePiece('d1', 'e1');
  await after(200_000);
  expect(sounds()).toEqual(['win']);
});

test('com acréscimo, o alerta só volta depois de passar de 30 segundos', async () => {
  await begin({ initial: 180, increment: 2 });
  await exchange();
  await after(161_000);
  expect(sounds()).toEqual(['start', 'low-time']);
  // 19 s: joga dois lances rápidos, sobe a 23 e desce de novo.
  await exchange();
  await exchange();
  await after(5000);
  expect(sounds()).toEqual(['start', 'low-time']);
  // Doze lances rápidos levam o tempo a mais de 30 s.
  for (let count = 0; count < 12; count++) await exchange();
  await after(30_000);
  expect(sounds().filter((sound) => sound === 'low-time')).toHaveLength(2);
});

test('em outra aba, o lance do Stockfish, o alerta, os tiques e o resultado tocam', async () => {
  await begin({ initial: 180, increment: 0 });
  listenAgain();
  void play.movePiece('d1', 'e1');
  await after(100);
  app.tab = 'history';
  await after(200_000);
  expect(sounds()).toEqual(['move', 'low-time', 'tick', 'tick', 'tick', 'tick', 'tick', 'loss']);
});

test('na aba Jogar quem toca o lance é o tabuleiro, menos quando ele mostra um lance antigo', async () => {
  await begin();
  await exchange();
  expect(sounds()).toEqual(['start']);
  void play.movePiece('d1', 'e1');
  await after(100);
  await play.look(1);
  await after(1000);
  expect(sounds()).toEqual(['start', 'move']);
});

test('no mudo nada toca', async () => {
  listen({ volume: 0 });
  await begin();
  play.resign();
  await after(1000);
  expect(sounds()).toEqual([]);
});

test('com "Sons além das peças" desligado, só as peças tocam', async () => {
  listen({ extra_sounds: false });
  await begin({ initial: 180, increment: 0 });
  void play.movePiece('d1', 'e1');
  await after(100);
  app.tab = 'history';
  await after(200_000);
  expect(sounds()).toEqual(['move']);
});

test('o volume escolhido vale para todos os sons', async () => {
  listen({ volume: 1 });
  await begin();
  play.resign();
  expect([sounds(), volumes]).toEqual([['start', 'loss'], [0.1, 0.1]]);
});
