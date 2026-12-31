<script lang="ts">
  import type { Clock } from '../api';
  import { t } from '../i18n/index.svelte';
  import { play } from '../stores/play.svelte';

  const CLOCKS: (Clock | null)[] = [
    null,
    { initial: 180, increment: 0 },
    { initial: 180, increment: 2 },
    { initial: 300, increment: 0 },
    { initial: 600, increment: 0 },
    { initial: 900, increment: 10 },
  ];
  const isChosen = (option: Clock | null) =>
    option?.initial === play.clockChoice?.initial && option?.increment === play.clockChoice?.increment;

  function clockName(option: Clock | null): string {
    if (!option) return t('play.no_clock');
    const minutes = option.initial / 60;
    return option.increment ? `${minutes} min + ${option.increment} s` : `${minutes} min`;
  }
</script>

{#snippet choice(label: string, chosen: boolean, onclick: () => void)}
  <button class="option" role="radio" aria-checked={chosen} {onclick}>{label}</button>
{/snippet}

<h2>{t('play.new_title')}</h2>

<h3 id="color">{t('play.color')}</h3>
<div class="choices three" role="radiogroup" aria-labelledby="color">
  {#each ['white', 'black', 'random'] as const as color (color)}
    {@render choice(t(`play.color_${color}`), play.color === color, () => play.choose(color))}
  {/each}
</div>

<h3 id="level">{t('play.level')}</h3>
<div class="choices" role="radiogroup" aria-labelledby="level">
  {#each ['newcomer', 'beginner', 'intermediate', 'hard'] as const as strength (strength)}
    {@render choice(t(`play.${strength}`), play.strength === strength, () => (play.strength = strength))}
  {/each}
</div>
<p class="muted">{t(`play.${play.strength}_hint`)}</p>

<h3 id="clock">{t('play.clock')}</h3>
<div class="choices three" role="radiogroup" aria-labelledby="clock">
  {#each CLOCKS as option (clockName(option))}
    {@render choice(clockName(option), isChosen(option), () => (play.clockChoice = option))}
  {/each}
</div>
<p class="muted">
  {t(play.clockChoice ? 'play.clock_hint' : 'play.no_clock_hint')}
  {#if play.clockChoice?.increment}{t('play.increment_hint', { seconds: play.clockChoice.increment })}{/if}
</p>

<style>
  h2 {
    font-size: 19px;
    line-height: 1.3;
  }

  h3 {
    margin-bottom: -4px;
    font-size: 14px;
  }

  .choices {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
    /* O contorno da opção escolhida não pode ser cortado pela rolagem. */
    padding: 0 2px;
  }

  .three {
    grid-template-columns: repeat(3, 1fr);
  }

  .option {
    justify-content: center;
    padding: 8px 6px;
    background: var(--panel-raised);
    font-size: 14px;
    font-weight: 600;
    line-height: 1.3;
    text-align: center;
  }

  .option:hover {
    background: var(--panel-hover);
  }

  p {
    font-size: 14px;
    line-height: 1.4;
  }
</style>
