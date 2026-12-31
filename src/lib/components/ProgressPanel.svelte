<script lang="ts">
  import { describeError } from '../errors';
  import { formatShare, inLanguage, t } from '../i18n/index.svelte';
  import { describeMove } from '../moveText';
  import { coach } from '../stores/coach.svelte';
  import { progress } from '../stores/progress.svelte';
  import { trainer } from '../stores/trainer.svelte';
  import PieceIcon from './PieceIcon.svelte';
  import TrainingChart from './TrainingChart.svelte';

  /** `trail` são as aulas principais: as variações são opcionais e não entram na conta. */
  let { opening, trail }: { opening: string; trail: string[] } = $props();

  const data = $derived(progress.of(opening, coach.side));
</script>

{#if progress.error}<p class="message" role="alert">{describeError(progress.error)}</p>{/if}
{#if data}
  {#if data.training_count === 0}
    <section>
      <h3>{t('progress.empty')}</h3>
      <p>{t('progress.empty_hint')}</p>
      <button class="button primary" onclick={() => (coach.mode = 'trainer')}>{t('progress.go_train')}</button>
    </section>
  {:else}
    <section>
      {#if data.trend}
        <h3>{t(`progress.${data.trend.direction}`)}</h3>
        <dl class="trend">
          <div><dt>{t('progress.before')}</dt><dd class="muted">{formatShare(data.trend.before)}</dd></div>
          <div><dt>{t('progress.now')}</dt><dd>{formatShare(data.trend.now)}</dd></div>
        </dl>
        <p class="muted">{t('progress.compared', { count: data.trend.compared })}</p>
      {:else}
        <h3>{t('progress.early')}</h3>
        <p>{t('progress.missing', { count: data.missing_to_compare })}</p>
      {/if}
    </section>
    <TrainingChart trainings={data.trainings} />
  {/if}

  <p class="facts">
    <span>{t('progress.lessons', { seen: trail.filter((id) => data.lessons.includes(id)).length, total: trail.length })}</span>
    <span>{t('progress.trainings', { count: data.training_count })}</span>
  </p>

  <!-- Jogar a aula sozinho também traz posições para rever, antes de qualquer treino. -->
  {#if data.training_count > 0 || data.review.length > 0}
    <section>
      <h3>{t('progress.review')}</h3>
      {#if data.review.length === 0}
        <p>{t('progress.review_empty')}</p>
      {:else}
        <p class="muted">{t('progress.review_hint')}</p>
        <ul>
          {#each data.review as item (item.line.join())}
            <li>
              <PieceIcon piece={item.move.piece} color={item.move.black ? 'black' : 'white'} />
              <span class="words">
                <strong>{t('trainer.they_played')}: {describeMove(item.move)}</strong>
                <span class="muted">
                  {#if item.name}{inLanguage(item.name)}<br />{/if}
                  {t('progress.missed', { missed: item.missed, seen: item.seen })}
                </span>
              </span>
              <button class="button" onclick={() => void trainer.start(opening, coach.side, item.line)}>
                {t('trainer.start')}
              </button>
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  {/if}
{/if}

<style>
  section {
    display: grid;
    gap: 8px;
    justify-items: start;
  }

  p {
    line-height: 1.5;
  }

  h3 {
    font-size: 18px;
  }

  .trend {
    display: flex;
    gap: 32px;
    margin: 0;
  }

  dt {
    color: var(--text-muted);
    font-size: 14px;
  }

  dd {
    margin: 0;
    font-size: 34px;
    font-weight: 700;
    line-height: 1.2;
  }

  .facts {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 24px;
    padding: 10px 0;
    border-block: 1px solid var(--border);
    font-weight: 600;
  }

  ul {
    display: grid;
    gap: 2px;
    width: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 12px;
    border-radius: var(--radius);
    background: var(--panel);
  }

  li :global(.cg-wrap) {
    font-size: 24px;
  }

  .words {
    display: grid;
    flex: 1;
    gap: 2px;
    line-height: 1.4;
  }

  .words .muted {
    font-size: 14px;
  }
</style>
