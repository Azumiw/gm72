<script lang="ts">
  import type { Verdict } from '../api';
  import { t } from '../i18n/index.svelte';

  let { verdict }: { verdict: Verdict } = $props();
</script>

<span class={verdict}>{t(`verdict.${verdict}`)}</span>

<style>
  span {
    padding: 2px 8px;
    border-radius: 5px;
    background: var(--class-best);
    color: var(--on-class);
    font-size: 13px;
    font-weight: 700;
  }

  .good {
    background: var(--class-good-dark);
  }

  .inaccuracy {
    background: var(--class-inaccuracy);
    color: var(--on-inaccuracy);
  }

  .mistake {
    background: var(--class-mistake);
    color: var(--on-inaccuracy);
  }

  .trap,
  .blunder {
    background: var(--class-blunder);
  }
</style>
