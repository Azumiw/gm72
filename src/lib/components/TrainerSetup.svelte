<script lang="ts">
  import { t } from '../i18n/index.svelte';
  import { coach } from '../stores/coach.svelte';
  import { progress } from '../stores/progress.svelte';
  import { trainer } from '../stores/trainer.svelte';

  let { opening }: { opening: string } = $props();
</script>

<p>
  {t('trainer.intro')}
  {#if progress.of(opening, coach.side)?.lessons.length === 0}<span class="muted">{t('trainer.first')}</span>{/if}
</p>
<h3 id="level">{t('trainer.level')}</h3>
<div class="options" role="radiogroup" aria-labelledby="level">
  {#each ['beginner', 'intermediate'] as const as level (level)}
    <button class="option" role="radio" aria-checked={trainer.level === level} onclick={() => (trainer.level = level)}>
      <span class="words">
        <strong>{t(`trainer.${level}`)}</strong>
        <span class="muted">{t(`trainer.${level}_hint`)}</span>
      </span>
    </button>
  {/each}
</div>
<button class="button primary" onclick={() => void trainer.start(opening, coach.side)}>{t('trainer.start')}</button>

<style>
  p {
    line-height: 1.5;
  }

  h3 {
    margin-bottom: -10px;
    font-size: 15px;
  }

  .primary {
    justify-self: start;
  }
</style>
