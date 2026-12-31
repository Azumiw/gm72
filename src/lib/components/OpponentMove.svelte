<script lang="ts">
  import type { Move } from '../api';
  import MoveText from './MoveText.svelte';
  import PieceIcon from './PieceIcon.svelte';

  let { label, move }: { label: string; move: Move } = $props();
</script>

<!-- O lance que a pessoa precisa responder, em destaque. -->
<div class="move">
  <span class="icon"><PieceIcon piece={move.piece} color={move.black ? 'black' : 'white'} /></span>
  <span class="words">
    <span class="label">{label}</span>
    <strong><MoveText {move} /></strong>
  </span>
</div>

<style>
  .move {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    border-radius: var(--radius);
    background: var(--panel-raised);
  }

  .icon {
    display: flex;
    font-size: 26px;
  }

  .words {
    display: grid;
    line-height: 1.4;
  }

  .label {
    color: var(--text-muted);
    font-size: 13px;
  }
</style>
