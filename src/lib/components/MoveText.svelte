<script lang="ts">
  import type { Move } from '../api';
  import { formatSan } from '../i18n/index.svelte';
  import { describeMove } from '../moveText';

  let { move }: { move: Move } = $props();

  // A sigla de um lance de peão é só a casa: "Peão para g4 g4" não ensinaria nada.
  const repeats = $derived(move.san.replace(/[+#]$/, '') === move.to);
</script>

<!-- O lance por extenso, com a sigla pequena ao lado para quem quer aprendê-la. -->
{describeMove(move)}{#if !repeats}&nbsp;<span>{formatSan(move.san)}</span>{/if}

<style>
  span {
    color: var(--text-muted);
    font-size: 14px;
    font-weight: 400;
  }
</style>
