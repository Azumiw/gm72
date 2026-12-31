import type { Move } from './api';
import captureUrl from '../assets/sounds/capture.wav';
import castleUrl from '../assets/sounds/castle.wav';
import checkUrl from '../assets/sounds/check.wav';
import moveUrl from '../assets/sounds/move.wav';
import promoteUrl from '../assets/sounds/promote.wav';
import { app } from './stores/app.svelte';

const URLS = {
  move: moveUrl,
  capture: captureUrl,
  castle: castleUrl,
  promote: promoteUrl,
  check: checkUrl,
};
export type Sound = keyof typeof URLS;

/** Só batidas de madeira. As notas ficam sempre no mesmo tom, senão desafinam. */
const KNOCKS: readonly Sound[] = ['move', 'capture', 'castle'];

const loaded: Partial<Record<Sound, HTMLAudioElement>> = {};

export function play(sound: Sound): void {
  const volume = app.settings?.settings.volume ?? 0;
  if (volume === 0) return;
  const audio = (loaded[sound] ??= new Audio(URLS[sound]));
  if (KNOCKS.includes(sound)) {
    // Um tom um pouco diferente a cada vez, como numa mesa de verdade.
    audio.preservesPitch = false;
    audio.playbackRate = 0.95 + Math.random() * 0.1;
  }
  audio.volume = volume / 10;
  audio.currentTime = 0;
  // Sem placa de som, o jogo segue normalmente.
  audio.play().catch(() => {});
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
