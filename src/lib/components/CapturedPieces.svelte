<script lang="ts">
  import type { Color, Piece, PlayView } from '../api';
  import { t } from '../i18n/index.svelte';

  /** `by` é quem capturou. */
  let { by, material }: { by: Color; material: PlayView['material'] } = $props();

  const pieces = $derived(by === 'white' ? material.by_white : material.by_black);
  const captured = $derived(by === 'white' ? 'black' : 'white');
  /** Só quem está na frente mostra o número. */
  const lead = $derived(by === 'white' ? material.balance : -material.balance);
  /** Peças iguais ficam quase umas sobre as outras, para caber tudo na faixa. */
  const groups = $derived.by(() => {
    const result: Piece[][] = [];
    for (const piece of pieces) {
      if (result.at(-1)?.[0] === piece) result.at(-1)!.push(piece);
      else result.push([piece]);
    }
    return result;
  });
  const label = $derived(t('play.captured', { pieces: groups.map((group) => `${group.length} ${t(`piece.${group[0]!}`)}`).join(', ') }));
</script>

{#if pieces.length > 0}
  <!-- O fundo é o de uma casa, para as peças pretas aparecerem na tela escura. -->
  <span class="cg-wrap" role="img" aria-label={label}>
    {#each groups as group, index (index)}
      <span class="group">{#each group as piece, position (position)}<piece class="{piece} {captured}"></piece>{/each}</span>
    {/each}
  </span>
{/if}
{#if lead > 0}<span class="lead numbers" title={t('play.ahead', { points: lead })}>+{lead}</span>{/if}

<style>
  .cg-wrap {
    display: inline-flex;
    flex: none;
    gap: 3px;
    width: auto;
    height: 24px;
    padding: 1px 5px;
    border-radius: 5px;
    background: var(--square-dark);
  }

  .group {
    display: inline-flex;
  }

  piece {
    position: relative;
    width: 22px;
    height: 22px;
    background-size: cover;
  }

  piece + piece {
    margin-left: -13px;
  }

  .lead {
    font-weight: 700;
  }
</style>
