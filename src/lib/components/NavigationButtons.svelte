<script lang="ts">
  import { t } from '../i18n/index.svelte';

  interface Props {
    /** Sem eles, os botões falam dos lances da partida. */
    labels?: { first: string; previous: string; next: string; last: string };
    atStart: boolean;
    atEnd: boolean;
    onfirst: () => void;
    onprevious: () => void;
    onnext: () => void;
    onlast: () => void;
  }
  let { labels, atStart, atEnd, onfirst, onprevious, onnext, onlast }: Props = $props();
</script>

{#snippet control(label: string, path: string, action: () => void, disabled: boolean)}
  <button class="button" onclick={action} {disabled} aria-label={label} title={label}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d={path} /></svg>
  </button>
{/snippet}

<div class="controls">
  {@render control(labels?.first ?? t('move.first'), 'M6 5v14M18 5l-8 7 8 7', onfirst, atStart)}
  {@render control(labels?.previous ?? t('move.previous'), 'M15 5l-8 7 8 7', onprevious, atStart)}
  {@render control(labels?.next ?? t('move.next'), 'M9 5l8 7-8 7', onnext, atEnd)}
  {@render control(labels?.last ?? t('move.last'), 'M18 5v14M6 5l8 7-8 7', onlast, atEnd)}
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
