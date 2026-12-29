<script lang="ts">
  import type { TrainingResult } from '../api';
  import { formatShare, formatTimestamp, t } from '../i18n/index.svelte';

  let { trainings }: { trainings: TrainingResult[] } = $props();

  let pointed = $state<number | null>(null);
  /** Sem o mouse em cima, a legenda fala do treino mais recente. */
  const shown = $derived(trainings[pointed ?? trainings.length - 1]);

  const describe = (training: TrainingResult) =>
    `${formatTimestamp(training.finished_at)}: ${t('trainer.hits', { hits: training.hits, total: training.total })}`;
</script>

<figure>
  <figcaption>
    <strong>{t('progress.chart')}</strong>
    {#if shown}<span class="muted numbers" aria-hidden="true">{describe(shown)}</span>{/if}
  </figcaption>
  <div class="plot">
    <div class="scale numbers" aria-hidden="true">
      <span>{formatShare(1)}</span><span>{formatShare(0.5)}</span><span>{formatShare(0)}</span>
    </div>
    <ol onmouseleave={() => (pointed = null)}>
      {#each trainings as training, index (index)}
        <li aria-label={describe(training)} class={{ pointed: pointed === index }} onmouseenter={() => (pointed = index)}>
          <span class="bar" style:height={`${(training.hits / training.total) * 100}%`}></span>
        </li>
      {/each}
    </ol>
  </div>
  <p class="muted" aria-hidden="true">{t('progress.chart_order')}</p>
</figure>

<style>
  figure {
    display: grid;
    gap: 10px;
    margin: 0;
    padding: 14px;
    border-radius: 12px;
    background: var(--panel);
  }

  figcaption {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 2px 16px;
  }

  .plot {
    display: flex;
    gap: 8px;
    height: 130px;
  }

  .scale {
    display: flex;
    flex-direction: column;
    justify-content: space-between;
    /* O meio de cada número fica na altura da linha dele. */
    margin-block: -0.6em;
    color: var(--text-muted);
    font-size: 12px;
    line-height: 1.2;
    text-align: right;
  }

  ol {
    display: flex;
    flex: 1;
    margin: 0;
    padding: 0;
    border-bottom: 1px solid var(--text-muted);
    background: linear-gradient(var(--border), var(--border)) 0 0 / 100% 1px no-repeat,
      linear-gradient(var(--border), var(--border)) 0 50% / 100% 1px no-repeat;
    list-style: none;
  }

  /* A coluna inteira responde ao mouse, não só a barra. */
  li {
    display: flex;
    flex: 0 1 36px;
    align-items: end;
    justify-content: center;
  }

  .bar {
    width: min(20px, 100% - 2px);
    /* Um treino sem acertos também aparece. */
    min-height: 3px;
    border-radius: 4px 4px 0 0;
    background: var(--accent);
  }

  li.pointed .bar {
    background: var(--accent-hover);
  }

  p {
    font-size: 13px;
  }
</style>
