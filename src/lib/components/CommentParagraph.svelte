<script lang="ts">
  import type { Segment } from '../api';
  import { coach } from '../stores/coach.svelte';
  import MoveChip from './MoveChip.svelte';

  let { segments }: { segments: Segment[] } = $props();
</script>

<!-- Tudo colado: um espaço entre as partes apareceria antes da pontuação. -->
<p>{#each segments as segment, index (index)}{#if segment.kind === 'plain'}{segment.text}{:else}<MoveChip
        inline
        move={segment.move}
        onclick={() => coach.showMention(segment.path)}
      />{/if}{/each}</p>

<style>
  p {
    line-height: 1.6;
  }
</style>
