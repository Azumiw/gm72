<script lang="ts">
  import type { GameMove } from '../api';
  import { formatSan, t } from '../i18n/index.svelte';
  import { describeMove } from '../moveText';
  import { analysis } from '../stores/analysis.svelte';
  import ClassIcon from './ClassIcon.svelte';

  interface Cell {
    move: GameMove;
    ply: number;
  }

  /** Um par de lances por linha. Partidas por FEN podem começar com as pretas. */
  const rows = $derived.by(() => {
    const result: { number: number; white?: Cell; black?: Cell }[] = [];
    analysis.game?.moves.forEach((move, index) => {
      const cell = { move, ply: index + 1 };
      const current = result.at(-1);
      if (move.black && current?.number === move.number) current.black = cell;
      else result.push({ number: move.number, [move.black ? 'black' : 'white']: cell });
    });
    return result;
  });

  let list: HTMLElement;
  $effect(() => {
    void analysis.ply;
    list.querySelector('.current')?.scrollIntoView({ block: 'nearest' });
  });
</script>

{#snippet cellButton(cell: Cell | undefined)}
  {#if cell}
    <button
      class={{ current: cell.ply === analysis.ply }}
      aria-current={cell.ply === analysis.ply ? 'step' : undefined}
      onclick={() => analysis.goTo(cell.ply)}
      title={describeMove(cell.move)}
    >
      <span class="icon">{#if cell.move.class}<ClassIcon moveClass={cell.move.class} />{/if}</span>
      {formatSan(cell.move.san)}
    </button>
  {:else}
    <span class="missing">…</span>
  {/if}
{/snippet}

<div bind:this={list} role="group" aria-label={t('move.list')}>
  {#each rows as row (row.number)}
    <div class="row">
      <span class="number numbers">{row.number}.</span>
      {@render cellButton(row.white)}
      {#if row.black || row !== rows.at(-1)}{@render cellButton(row.black)}{/if}
    </div>
  {/each}
</div>

<style>
  .row {
    display: grid;
    grid-template-columns: 40px 1fr 1fr;
    align-items: center;
    padding: 1px 0;
  }

  .row:nth-child(even) {
    background: rgb(255 255 255 / 3%);
  }

  .number {
    padding-left: 8px;
    color: var(--text-muted);
    font-size: 13px;
  }

  button {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 4px 6px;
    border-radius: 5px;
    font-weight: 600;
    text-align: left;
  }

  button:focus-visible {
    outline-offset: -2px;
  }

  button:hover {
    background: var(--panel-raised);
  }

  button.current {
    background: var(--panel-hover);
    box-shadow: inset 0 -2px 0 var(--accent);
  }

  .icon {
    width: 18px;
    height: 18px;
  }

  .missing {
    padding-left: 31px;
    color: var(--text-muted);
  }
</style>
