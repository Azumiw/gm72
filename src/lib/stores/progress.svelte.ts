// O que a pessoa já estudou: aulas vistas, treinos e o que rever.
import * as api from '../api';
import type { Color, CommandError, OpeningProgress } from '../api';
import { toCommandError } from '../errors';

class ProgressStore {
  /** Por abertura e lado. */
  #loaded = $state.raw<Record<string, OpeningProgress>>({});
  error = $state.raw<CommandError | null>(null);

  /** `undefined` enquanto não carregou. */
  of(opening: string, side: Color): OpeningProgress | undefined {
    return this.#loaded[`${opening} ${side}`];
  }

  /** Ao recarregar, o que está na tela continua até a resposta chegar. */
  async load(opening: string, side: Color): Promise<void> {
    try {
      const loaded = await api.getProgress(opening, side);
      this.#loaded = { ...this.#loaded, [`${opening} ${side}`]: loaded };
      this.error = null;
    } catch (thrown) {
      this.error = toCommandError(thrown);
    }
  }
}

export const progress = new ProgressStore();
