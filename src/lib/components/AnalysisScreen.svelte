<script lang="ts">
  import type { Color } from '../api';
  import { t } from '../i18n/index.svelte';
  import { analysis } from '../stores/analysis.svelte';
  import AnalysisPanel from './AnalysisPanel.svelte';
  import Board from './Board.svelte';
  import EvalBar from './EvalBar.svelte';

  const top = $derived<Color>(analysis.flipped ? 'white' : 'black');
  const bottom = $derived<Color>(analysis.flipped ? 'black' : 'white');

  const SHORTCUTS: Record<string, () => void> = {
    ArrowLeft: () => analysis.previous(),
    ArrowRight: () => analysis.next(),
    Home: () => analysis.first(),
    End: () => analysis.last(),
    Escape: () => (analysis.promotion ? analysis.cancelPromotion() : analysis.backToGame()),
  };

  function handleKey(event: KeyboardEvent) {
    // Com um campo em uso, as teclas são dele.
    const typing = event.target instanceof HTMLElement && event.target.closest('input, select, textarea');
    const shortcut = SHORTCUTS[event.key];
    if (typing || !shortcut || event.ctrlKey || event.altKey || event.metaKey) return;
    event.preventDefault();
    shortcut();
  }
</script>

<svelte:window onkeydown={handleKey} />

{#snippet player(color: Color, withFlip = false)}
  <div class="player">
    <span class="swatch {color}"></span>
    <span class="name">{analysis.game?.tags[color] || t(`common.${color}`)}</span>
    {#if analysis.game?.tags[`${color}_elo`]}<span class="muted numbers">({analysis.game.tags[`${color}_elo`]})</span>{/if}
    {#if withFlip}
      <button class="flip" onclick={() => (analysis.flipped = !analysis.flipped)} aria-label={t('board.flip')} title={t('board.flip')}>
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 20V5M4 9l4-4 4 4M16 4v15M12 15l4 4 4-4" /></svg>
      </button>
    {/if}
  </div>
{/snippet}

<div class="screen">
  <div class="board-area">
    <div class="board-column">
      {@render player(top)}
      <div class="board-row">
        <EvalBar />
        <Board />
      </div>
      {@render player(bottom, true)}
    </div>
  </div>
  <AnalysisPanel />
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
    --player-height: 32px;
    --board-size: round(
      down,
      min(100cqw - var(--bar-width) - var(--bar-gap), 100cqh - 2 * var(--player-height)),
      8px
    );
    width: calc(var(--board-size) + var(--bar-width) + var(--bar-gap));
  }

  .board-row {
    display: flex;
    gap: var(--bar-gap);
    height: var(--board-size);
  }

  .player {
    display: flex;
    align-items: center;
    gap: 8px;
    height: var(--player-height);
    padding-left: calc(var(--bar-width) + var(--bar-gap));
  }

  .name {
    overflow: hidden;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .flip {
    display: grid;
    flex: none;
    margin-left: auto;
    padding: 3px 8px;
    border-radius: var(--radius);
    color: var(--text-muted);
  }

  .flip:hover {
    background: var(--panel-raised);
    color: var(--text);
  }

  .flip svg {
    width: 21px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .swatch {
    flex: none;
    width: 14px;
    height: 14px;
    border: 1px solid var(--eval-middle);
    border-radius: 3px;
    background: var(--eval-black);
  }

  .swatch.white {
    background: var(--eval-white);
  }
</style>
