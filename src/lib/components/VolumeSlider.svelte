<script lang="ts">
  import { t } from '../i18n/index.svelte';
  import { play } from '../sounds';
  import { app } from '../stores/app.svelte';

  let { id }: { id: string } = $props();

  const saved = $derived(app.settings?.settings.volume ?? 0);
  /** O valor enquanto se arrasta: só é salvo ao soltar. */
  let dragged = $state<number | null>(null);
  const volume = $derived(dragged ?? saved);

  async function save(chosen: number) {
    await app.save({ volume: chosen });
    dragged = null;
    // Uma amostra, para escolher de ouvido.
    play('move');
  }
</script>

<div>
  <input
    {id}
    type="range"
    min="0"
    max="10"
    step="1"
    value={volume}
    aria-valuetext={volume === 0 ? t('settings.muted') : String(volume)}
    oninput={(event) => (dragged = event.currentTarget.valueAsNumber)}
    onchange={(event) => void save(event.currentTarget.valueAsNumber)}
  />
  <span class="numbers">
    {#if volume === 0}
      <svg viewBox="0 0 24 24" role="img" aria-label={t('settings.muted')}>
        <path d="M3 9.5v5h4l5 4.5V5L7 9.5z" fill="currentColor" />
        <path d="m16 9.5 5 5m0-5-5 5" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" />
      </svg>
    {:else}
      {volume}
    {/if}
  </span>
</div>

<style>
  div {
    display: flex;
    align-items: center;
    gap: 12px;
  }

  input {
    flex: 1;
    min-width: 0;
    accent-color: var(--accent);
    cursor: pointer;
  }

  /* Largura fixa: a barra não pode encolher quando o número vira desenho. */
  span {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    font-weight: 600;
  }

  svg {
    width: 22px;
    height: 22px;
    color: var(--text-muted);
  }
</style>
