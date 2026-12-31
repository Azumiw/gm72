<script lang="ts">
  import type { Color } from '../api';
  import { clockText, LOW_TIME } from '../clockText';
  import { t } from '../i18n/index.svelte';
  import { clock } from '../stores/clock.svelte';

  let { side, turn }: { side: Color; turn: boolean } = $props();

  const left = $derived(clock.shown(side));
</script>

{#if left < LOW_TIME}<span class="low">{t('play.low_time')}</span>{/if}
<span class={['clock', 'numbers', { turn, short: left < LOW_TIME }]} role="timer" aria-label={t('play.clock')}>{clockText(left)}</span>

<style>
  .clock {
    flex: none;
    min-width: 62px;
    padding: 2px 9px;
    border-radius: 5px;
    background: var(--panel);
    color: var(--text-muted);
    font-size: 17px;
    font-weight: 700;
    text-align: center;
  }

  .turn {
    background: var(--eval-white);
    color: var(--panel);
  }

  .short {
    box-shadow: inset 0 0 0 2px var(--caution);
  }

  .low {
    color: var(--caution);
    font-size: 13px;
    font-weight: 600;
    white-space: nowrap;
  }

  /* A cor do contorno já avisa quando falta espaço para as palavras. */
  @container (width < 610px) or (height < 680px) {
    .low {
      display: none;
    }
  }
</style>
