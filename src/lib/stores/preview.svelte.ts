// O que está sob o mouse no painel, mostrado no tabuleiro: um lance ou uma casa.
import type { DrawShape } from '@lichess-org/chessground/draw';
import type { Key } from '@lichess-org/chessground/types';

interface Arrow {
  from: string;
  to: string;
}

class PreviewStore {
  arrow = $state.raw<Arrow | null>(null);
  square = $state<string | null>(null);

  /** `null` quando o mouse não está sobre nada. */
  shapes = $derived.by((): DrawShape[] | null => {
    if (this.arrow) return [{ orig: this.arrow.from as Key, dest: this.arrow.to as Key, brush: 'best' }];
    return this.square ? [{ orig: this.square as Key, brush: 'best' }] : null;
  });

  clear(): void {
    this.arrow = this.square = null;
  }
}

export const preview = new PreviewStore();
