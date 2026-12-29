<script lang="ts">
  import { t } from '../i18n/index.svelte';

  let { onflip }: { onflip: () => void } = $props();
</script>

<button onclick={onflip} aria-label={t('board.flip')} title={t('board.flip')}>
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 20V5M4 9l4-4 4 4M16 4v15M12 15l4 4 4-4" /></svg>
</button>

<style>
  button {
    display: grid;
    flex: none;
    margin-left: auto;
    padding: 3px 8px;
    border-radius: var(--radius);
    color: var(--text-muted);
  }

  button:hover {
    background: var(--panel-raised);
    color: var(--text);
  }

  svg {
    width: 21px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
