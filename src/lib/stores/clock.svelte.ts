// O relógio da partida. Conta o tempo real, então continua certo com a tela em outra aba.
import type { Color } from '../api';

/** De quanto em quanto tempo o mostrador é atualizado. */
const TICK = 100;

class ClockStore {
  /** O que cada lado tinha quando a contagem atual começou, em milissegundos. */
  left = $state.raw<Record<Color, number>>({ white: 0, black: 0 });
  running = $state<Color | null>(null);
  #elapsed = $state(0);
  #since = 0;
  /** Quanto a contagem atual pode gastar: o tempo imitado do adversário, ou tudo. */
  #limit = Infinity;
  #timer: ReturnType<typeof setInterval> | undefined;
  #onEmpty: (side: Color) => void = () => {};
  #onTick: (left: number) => void = () => {};

  shown(side: Color): number {
    return Math.max(0, this.left[side] - (this.running === side ? this.#elapsed : 0));
  }

  reset(time: number): void {
    this.stop();
    this.left = { white: time, black: time };
  }

  /**
   * Conta o tempo de `side` e avisa se ele acabar. `onTick` recebe o que resta a
   * cada atualização do mostrador.
   */
  start(side: Color, onEmpty: (side: Color) => void, { limit = Infinity, onTick = (_left: number) => {} } = {}): void {
    this.stop();
    this.running = side;
    this.#since = performance.now();
    this.#limit = limit;
    this.#onEmpty = onEmpty;
    this.#onTick = onTick;
    this.#timer = setInterval(() => this.#tick(), TICK);
  }

  /** Para a contagem e desconta o que foi gasto. Devolve de quem era. */
  stop(): Color | null {
    const side = this.running;
    if (!side) return null;
    clearInterval(this.#timer);
    this.#measure();
    this.left = { ...this.left, [side]: this.shown(side) };
    this.running = null;
    this.#elapsed = 0;
    return side;
  }

  add(side: Color, time: number): void {
    this.left = { ...this.left, [side]: this.left[side] + time };
  }

  #measure(): void {
    this.#elapsed = Math.min(performance.now() - this.#since, this.#limit);
  }

  #tick(): void {
    this.#measure();
    const side = this.running;
    if (!side) return;
    const left = this.shown(side);
    if (left > 0) return this.#onTick(left);
    this.stop();
    this.#onEmpty(side);
  }
}

export const clock = new ClockStore();
