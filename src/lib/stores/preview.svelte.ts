// Lance sob o mouse no painel, mostrado como seta no tabuleiro.
interface Arrow {
  from: string;
  to: string;
}

class PreviewStore {
  arrow = $state.raw<Arrow | null>(null);
}

export const preview = new PreviewStore();
