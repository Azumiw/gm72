<script lang="ts">
  import type { Segment } from '../api';
  import MoveChip from './MoveChip.svelte';
  import SquareText from './SquareText.svelte';

  let { segments, onmention }: { segments: Segment[]; onmention: (path: string[]) => void } = $props();
</script>

<!-- Tudo colado: um espaço entre as partes apareceria antes da pontuação. -->
<p>{#each segments as segment, index (index)}{#if segment.kind === 'plain'}<SquareText text={segment.text} />{:else}<MoveChip
        inline
        move={segment.move}
        onclick={() => onmention(segment.path)}
      />{/if}{/each}</p>

<style>
  p {
    line-height: 1.6;
  }
</style>
