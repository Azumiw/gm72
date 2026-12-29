<script lang="ts">
  import type { Color } from '../api';
  import { t } from '../i18n/index.svelte';

  let { color, onchoose, oncancel }: { color: Color; onchoose: (piece: string) => void; oncancel: () => void } = $props();

  const PIECES = [
    { role: 'queen', letter: 'q' },
    { role: 'rook', letter: 'r' },
    { role: 'bishop', letter: 'b' },
    { role: 'knight', letter: 'n' },
  ] as const;

  let first = $state<HTMLButtonElement>();
  $effect(() => first?.focus());
</script>

<div class="overlay" role="dialog" aria-label={t('board.promotion')}>
  <div class="box">
    <p>{t('board.promotion')}</p>
    <!-- "cg-wrap" dá aos botões as mesmas imagens de peça do tabuleiro. -->
    <div class="pieces cg-wrap">
      {#each PIECES as { role, letter }, index (role)}
        {#if index === 0}
          <button bind:this={first} onclick={() => onchoose(letter)} aria-label={t(`piece.${role}`)} title={t(`piece.${role}`)}>
            <piece class="{role} {color}"></piece>
          </button>
        {:else}
          <button onclick={() => onchoose(letter)} aria-label={t(`piece.${role}`)} title={t(`piece.${role}`)}>
            <piece class="{role} {color}"></piece>
          </button>
        {/if}
      {/each}
    </div>
    <button class="button" onclick={oncancel}>{t('common.cancel')}</button>
  </div>
</div>

<style>
  .overlay {
    position: absolute;
    inset: 0;
    z-index: 20;
    display: grid;
    place-items: center;
    background: rgb(0 0 0 / 45%);
  }

  .box {
    display: grid;
    gap: 12px;
    justify-items: center;
    padding: 16px;
    border-radius: 12px;
    background: var(--panel);
    font-weight: 600;
  }

  .pieces {
    display: flex;
    gap: 6px;
  }

  .pieces button {
    position: relative;
    width: 64px;
    height: 64px;
    border-radius: var(--radius);
    background: var(--square-dark);
  }

  .pieces button:hover {
    background: var(--accent-hover);
  }

  .pieces piece {
    inset: 4px;
    width: auto;
    height: auto;
  }
</style>
