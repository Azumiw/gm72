<script lang="ts">
  import { t } from '../i18n/index.svelte';
  import { analysis } from '../stores/analysis.svelte';

  const total = $derived(analysis.game?.moves.length ?? 0);
  const atStart = $derived(!analysis.testLine && analysis.ply === 0);
  const atEnd = $derived(
    analysis.testLine ? analysis.testLine.index === analysis.testLine.moves.length : analysis.ply === total,
  );
</script>

{#snippet control(label: string, path: string, action: () => void, disabled: boolean)}
  <button class="button" onclick={action} {disabled} aria-label={label} title={label}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d={path} /></svg>
  </button>
{/snippet}

<div class="controls">
  {@render control(t('move.first'), 'M6 5v14M18 5l-8 7 8 7', () => analysis.first(), atStart)}
  {@render control(t('move.previous'), 'M15 5l-8 7 8 7', () => analysis.previous(), atStart)}
  {@render control(t('move.next'), 'M9 5l8 7-8 7', () => analysis.next(), atEnd)}
  {@render control(t('move.last'), 'M18 5v14M6 5l8 7-8 7', () => analysis.last(), atEnd)}
</div>

<style>
  .controls {
    /* Anterior e próximo no centro e maiores: são os mais usados, e errar o
       clique levava ao fim da partida. */
    display: grid;
    grid-template-columns: 1fr 2fr 2fr 1fr;
    gap: 10px;
  }

  button {
    display: grid;
    place-items: center;
    padding: 8px;
  }

  svg {
    width: 22px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
