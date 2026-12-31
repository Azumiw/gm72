import type { Move } from './api';
import captureUrl from '../assets/sounds/capture.wav';
import castleUrl from '../assets/sounds/castle.wav';
import checkUrl from '../assets/sounds/check.wav';
import drawUrl from '../assets/sounds/draw.wav';
import finishedUrl from '../assets/sounds/finished.wav';
import lossUrl from '../assets/sounds/loss.wav';
import lowTimeUrl from '../assets/sounds/low-time.wav';
import moveUrl from '../assets/sounds/move.wav';
import premoveUrl from '../assets/sounds/premove.wav';
import promoteUrl from '../assets/sounds/promote.wav';
import rightUrl from '../assets/sounds/right.wav';
import startUrl from '../assets/sounds/start.wav';
import tickUrl from '../assets/sounds/tick.wav';
import winUrl from '../assets/sounds/win.wav';
import wrongUrl from '../assets/sounds/wrong.wav';
import { app } from './stores/app.svelte';

const URLS = {
  move: moveUrl,
  capture: captureUrl,
  castle: castleUrl,
  promote: promoteUrl,
  check: checkUrl,
  // A partida contra o Stockfish.
  start: startUrl,
  premove: premoveUrl,
  lowTime: lowTimeUrl,
  tick: tickUrl,
  win: winUrl,
  loss: lossUrl,
  draw: drawUrl,
  // As aulas e o Treinador.
  right: rightUrl,
  wrong: wrongUrl,
  finished: finishedUrl,
};
export type Sound = keyof typeof URLS;

/** Só batidas de madeira. As notas ficam sempre no mesmo tom, senão desafinam. */
const KNOCKS: readonly Sound[] = ['move', 'capture', 'castle', 'premove', 'tick'];

/** Os que tocam mesmo com "Sons além das peças" desligado. */
const PIECES: readonly Sound[] = ['move', 'capture', 'castle', 'promote', 'check'];

const loaded: Partial<Record<Sound, HTMLAudioElement>> = {};

function playNow(sound: Sound): void {
  const settings = app.settings?.settings;
  if (!settings?.volume || (!settings.extra_sounds && !PIECES.includes(sound))) return;
  const audio = (loaded[sound] ??= new Audio(URLS[sound]));
  if (KNOCKS.includes(sound)) {
    // Um tom um pouco diferente a cada vez, como numa mesa de verdade.
    audio.preservesPitch = false;
    audio.playbackRate = 0.95 + Math.random() * 0.1;
  }
  audio.volume = settings.volume / 10;
  audio.currentTime = 0;
  // Sem placa de som, o jogo segue normalmente.
  audio.play().catch(() => {});
}

/** Toca agora ou depois de `delay` milissegundos. Devolve como desistir dele ou calá-lo. */
export function play(sound: Sound, delay = 0): () => void {
  let timer: ReturnType<typeof setTimeout> | undefined;
  if (delay === 0) playNow(sound);
  else timer = setTimeout(() => playNow(sound), delay);
  return () => {
    clearTimeout(timer);
    loaded[sound]?.pause();
  };
}

/** Para a nota não cobrir a batida da peça. */
const AFTER_PIECE = 150;
let forgetAnswer = () => {};

/**
 * Diz se o lance da aula foi certo, um pouco depois da peça. Um som novo toma o
 * lugar do anterior: no último lance, só se ouve o de conclusão.
 */
export function playAnswer(sound: 'right' | 'wrong' | 'finished', delay = AFTER_PIECE): void {
  forgetAnswer();
  forgetAnswer = play(sound, delay);
}

/** O tabuleiro de um FEN, casa por casa, e quantos lances de cada lado já houve. */
function readFen(fen: string): { board: string; ply: number } {
  const [rows = '', turn, , , , number] = fen.split(' ');
  const board = rows.replace(/\d/g, (empty) => ' '.repeat(Number(empty)));
  return { board, ply: Number(number) * 2 + (turn === 'b' ? 1 : 0) };
}

/**
 * O som da passagem entre duas posições (FEN), ou `null` se nada saiu do lugar.
 * `move` é o lance que levou a `after`: só conta quando a passagem é mesmo ele.
 * Voltar, ou pular para outro ponto, soa como um lance comum.
 */
export function soundBetween(before: string, after: string, move: Move | null = null): Sound | null {
  const [from, to] = [readFen(before), readFen(after)];
  if (from.board === to.board) return null;
  // Um lance muda no máximo quatro casas, no roque. Mais que isso é outra linha.
  const changed = [...to.board].filter((piece, index) => piece !== from.board[index]).length;
  if (move && to.ply === from.ply + 1 && changed <= 4) {
    if (move.check || move.mate) return 'check';
    if (move.promotion) return 'promote';
    if (move.castling) return 'castle';
  }
  const count = (board: string) => board.replace(/[^a-z]/gi, '').length;
  return count(to.board) === count(from.board) - 1 ? 'capture' : 'move';
}
