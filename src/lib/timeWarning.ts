import { LOW_TIME } from './clockText';
import { play } from './sounds';

/** Com acréscimo, o tempo pode voltar a subir: acima disto o alerta vale de novo. */
const SAFE_TIME = 30_000;
/** Os segundos finais, contados um a um. */
const LAST_SECONDS = 5;

const secondsIn = (left: number) => Math.ceil(left / 1000);

/** Avisa pelo som que o tempo da pessoa está acabando. */
export class TimeWarning {
  #warned = false;
  /** O segundo em que o relógio estava. O tique toca quando ele muda. */
  #second = Infinity;

  /** Uma partida nova. */
  reset(): void {
    this.#warned = false;
  }

  /** O relógio da pessoa vai começar a correr. */
  resume(left: number): void {
    this.#second = secondsIn(left);
  }

  /** O relógio chama isto várias vezes por segundo. */
  hear(left: number): void {
    if (left > SAFE_TIME) this.#warned = false;
    if (left < LOW_TIME && !this.#warned) {
      this.#warned = true;
      play('lowTime');
    }
    const second = secondsIn(left);
    if (second < this.#second && second <= LAST_SECONDS) play('tick');
    this.#second = second;
  }
}
