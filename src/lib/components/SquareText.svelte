<script lang="ts">
  import { onDestroy } from 'svelte';
  import { splitSquares } from '../squares';
  import { preview } from '../stores/preview.svelte';

  let { text }: { text: string } = $props();

  let shown = false;
  function show(square: string | null) {
    shown = square !== null;
    preview.square = square;
  }

  // Se o texto some com o mouse em cima, o aviso de saída não chega.
  onDestroy(() => shown && show(null));
</script>

<!-- Tudo colado: um espaço entre as partes apareceria antes da pontuação. -->
{#each splitSquares(text) as part, index (index)}{#if part.square}<span
      role="presentation"
      onmouseenter={() => show(part.square!)}
      onmouseleave={() => show(null)}>{part.text}</span
    >{:else}{part.text}{/if}{/each}

<style>
  span {
    border-radius: 3px;
    text-decoration: underline dotted var(--text-muted);
    text-underline-offset: 4px;
  }

  span:hover {
    background: var(--panel-hover);
    text-decoration-color: var(--accent);
  }
</style>
