<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    /** Faixas acima e abaixo do tabuleiro. */
    top: Snippet;
    bottom: Snippet;
    /** Sem ela, o tabuleiro ocupa também o lugar da barra. */
    bar?: Snippet;
    board: Snippet;
    panel: Snippet;
  }
  let { top, bottom, bar, board, panel }: Props = $props();
</script>

<!-- Tabuleiro com a barra de avaliação à esquerda e um painel à direita. -->
<div class="screen">
  <div class="board-area">
    <div class={['board-column', { bare: !bar }]}>
      <div class="strip">{@render top()}</div>
      <div class="board-row">
        {@render bar?.()}
        {@render board()}
      </div>
      <div class="strip">{@render bottom()}</div>
    </div>
  </div>
  {@render panel()}
</div>

<style>
  .screen {
    display: grid;
    grid-template-columns: minmax(0, 1fr) clamp(350px, 34vw, 470px);
    gap: 16px;
    height: 100%;
    padding: 12px 16px;
  }

  /* O tabuleiro ocupa o maior quadrado que couber, em múltiplos de 8 px para
     as casas terem todas o mesmo tamanho. */
  .board-area {
    container-type: size;
    display: grid;
    place-items: center;
    min-width: 0;
  }

  .board-column {
    --bar-width: 30px;
    --bar-gap: 8px;
    --strip-height: 32px;
    --board-size: round(
      down,
      min(100cqw - var(--bar-width) - var(--bar-gap), 100cqh - 2 * var(--strip-height)),
      8px
    );
    width: calc(var(--board-size) + var(--bar-width) + var(--bar-gap));
  }

  .board-column.bare {
    --bar-width: 0px;
    --bar-gap: 0px;
  }

  .board-row {
    display: flex;
    gap: var(--bar-gap);
    height: var(--board-size);
  }

  .strip {
    display: flex;
    align-items: center;
    gap: 8px;
    height: var(--strip-height);
    padding-left: calc(var(--bar-width) + var(--bar-gap));
  }
</style>
