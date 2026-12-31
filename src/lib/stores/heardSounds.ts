// Só para os testes: anota cada som pedido ao navegador e quando.
import { vi } from 'vitest';
import type { SettingsView } from '../api';
import { app } from './app.svelte';

export const heard: { sound: string; at: number }[] = [];
export const sounds = () => heard.map(({ sound }) => sound);
/** Só os que começaram, sem os que foram calados. */
export const played = () => heard.filter(({ sound }) => !sound.startsWith('cala '));
export const playedNames = () => played().map(({ sound }) => sound);

/** Esquece o que já tocou e volta o relógio dos horários a zero. */
export function listenAgain(): void {
  heard.length = 0;
  began = performance.now();
}
let began = 0;

class FakeAudio {
  volume = 1;
  playbackRate = 1;
  currentTime = 0;
  #playing = false;
  constructor(private url: string) {}

  #note(prefix: string): void {
    heard.push({ sound: prefix + this.url.replace(/^.*\/|\.wav$/g, ''), at: Math.round(performance.now() - began) });
  }
  async play(): Promise<void> {
    this.#playing = true;
    this.#note('');
  }
  pause(): void {
    if (this.#playing) this.#note('cala ');
    this.#playing = false;
  }
}

export function listen(settings: Partial<SettingsView['settings']> = {}): void {
  vi.stubGlobal('Audio', FakeAudio);
  app.settings = { settings: { volume: 10, ...settings } } as SettingsView;
  listenAgain();
}
