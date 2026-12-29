<script lang="ts">
  import type { Color, Piece } from '../api';

  let { piece, color }: { piece: Piece; color: Color } = $props();
</script>

<!-- "cg-wrap" dá as mesmas imagens de peça do tabuleiro. O fundo é o de uma casa,
     para as peças pretas aparecerem no painel escuro. -->
<span class="cg-wrap" aria-hidden="true"><piece class="{piece} {color}"></piece></span>

<style>
  .cg-wrap {
    display: inline-block;
    flex: none;
    width: 1.5em;
    height: 1.5em;
    border-radius: 4px;
    background: var(--square-dark);
    vertical-align: middle;
  }

  piece {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    background-size: cover;
  }
</style>
