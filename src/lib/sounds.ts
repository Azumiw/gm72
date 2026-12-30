import captureUrl from '../assets/sounds/capture.wav';
import moveUrl from '../assets/sounds/move.wav';
import { app } from './stores/app.svelte';

const URLS = { move: moveUrl, capture: captureUrl };
export type Sound = keyof typeof URLS;

const loaded: Partial<Record<Sound, HTMLAudioElement>> = {};

export function play(sound: Sound): void {
  const volume = app.settings?.settings.volume ?? 0;
  if (volume === 0) return;
  const audio = (loaded[sound] ??= new Audio(URLS[sound]));
  // Um tom um pouco diferente a cada vez, como numa mesa de verdade.
  audio.preservesPitch = false;
  audio.playbackRate = 0.95 + Math.random() * 0.1;
  audio.volume = volume / 10;
  audio.currentTime = 0;
  // Sem placa de som, o jogo segue normalmente.
  audio.play().catch(() => {});
}

/** O som da passagem entre duas posições (FEN), ou `null` se nada saiu do lugar. */
export function soundBetween(before: string, after: string): Sound | null {
  const [from, to] = [before, after].map((fen) => fen.split(' ')[0]!);
  if (from === to) return null;
  const count = (board: string) => board.replace(/[^a-z]/gi, '').length;
  return count(to!) === count(from!) - 1 ? 'capture' : 'move';
}
