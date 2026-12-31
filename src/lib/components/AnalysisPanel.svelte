<script lang="ts">
  import type { Quality } from '../api';
  import { describeError } from '../errors';
  import { t } from '../i18n/index.svelte';
  import { analysis } from '../stores/analysis.svelte';
  import { app } from '../stores/app.svelte';
  import AdvantageGraph from './AdvantageGraph.svelte';
  import EngineLines from './EngineLines.svelte';
  import MoveList from './MoveList.svelte';
  import NickQuestion from './NickQuestion.svelte';
  import NavigationButtons from './NavigationButtons.svelte';
  import QualitySelect from './QualitySelect.svelte';
  import SummaryTable from './SummaryTable.svelte';

  type Tab = 'moves' | 'summary';
  let chosenTab = $state<Tab | null>(null);
  // Sem escolha do usuário: resumo ao abrir a partida, lances ao navegar por ela.
  const tab = $derived<Tab>(chosenTab ?? (analysis.ply === 0 ? 'summary' : 'moves'));

  let chosenQuality = $state<Quality>('normal');
  // Sugere a qualidade em que a partida foi analisada ou, se nunca foi, a preferida.
  $effect(() => {
    chosenQuality = analysis.quality ?? app.settings?.settings.quality ?? 'normal';
  });
</script>

<aside>
  {#if analysis.error}
    <p class="message" role="alert">{describeError(analysis.error)}</p>
  {/if}

  {#if analysis.progress}
    <div class="progress">
      <p class="numbers" id="progress-text">
        {t('analysis.running', { done: Math.min(analysis.progress.done + 1, analysis.progress.total), total: analysis.progress.total })}
      </p>
      <progress value={analysis.progress.done} max={analysis.progress.total} aria-labelledby="progress-text"></progress>
      <button class="button" onclick={() => analysis.cancel()}>{t('common.cancel')}</button>
    </div>
  {:else}
    <EngineLines />
  {/if}

  {#if !analysis.isAnalyzing && analysis.historyId !== null}
    {#key analysis.historyId}<NickQuestion id={analysis.historyId} />{/key}
  {/if}

  {#if analysis.game?.summary}
    <div class="tabs" role="tablist">
      {#each ['moves', 'summary'] as const as name (name)}
        <button role="tab" id="tab-{name}" aria-selected={tab === name} aria-controls="tab-panel" onclick={() => (chosenTab = name)}>
          {t(`tab.${name}`)}
        </button>
      {/each}
    </div>
  {/if}
  <div class="scroll" id="tab-panel" role="tabpanel" aria-label={t(`tab.${tab}`)}>
    {#if analysis.game?.summary && tab === 'summary'}
      <SummaryTable summary={analysis.game.summary} />
    {:else}
      <MoveList />
    {/if}
    {#if !analysis.isAnalyzing && (!analysis.game?.summary || tab === 'summary')}
      <div class="reanalyze">
        {#if !analysis.game?.summary}<p class="muted">{t('analysis.not_analyzed')}</p>{/if}
        <QualitySelect bind:value={chosenQuality} label={t('analysis.quality')} />
        <button class="button" onclick={() => analysis.analyze(chosenQuality)}>
          {t(analysis.game?.summary ? 'analysis.reanalyze' : 'analysis.start')}
        </button>
      </div>
    {/if}
  </div>

  {#if analysis.game?.summary}<AdvantageGraph />{/if}
  <NavigationButtons
    atStart={!analysis.testLine && analysis.ply === 0}
    atEnd={analysis.testLine
      ? analysis.testLine.index === analysis.testLine.moves.length
      : analysis.ply === (analysis.game?.moves.length ?? 0)}
    onfirst={() => analysis.first()}
    onprevious={() => analysis.previous()}
    onnext={() => analysis.next()}
    onlast={() => analysis.last()}
  />
</aside>

<style>
  aside {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-height: 0;
    padding: 12px;
    border-radius: 12px;
    background: var(--panel);
    /* Em janelas baixas o painel inteiro rola, em vez de espremer a lista de lances. */
    overflow-y: auto;
  }

  aside > :global(*) {
    flex-shrink: 0;
  }

  /* Os botões de navegar ficam sempre à vista, mesmo com o painel rolando. */
  aside > :global(:last-child) {
    position: sticky;
    bottom: 0;
    background: var(--panel);
    box-shadow: 0 0 0 12px var(--panel);
    clip-path: inset(-6px 0 -12px);
  }

  .scroll {
    display: flex;
    flex-direction: column;
    flex: 1 1 0;
    gap: 14px;
    min-height: 96px;
    overflow-y: auto;
    scrollbar-gutter: stable;
  }

  .tabs {
    display: grid;
    grid-template-columns: 1fr 1fr;
    border-bottom: 1px solid var(--border);
  }

  .tabs button {
    padding: 7px;
    color: var(--text-muted);
    font-weight: 600;
  }

  .tabs button:hover {
    color: var(--text);
  }

  .tabs button[aria-selected='true'] {
    box-shadow: inset 0 -3px 0 var(--accent);
    color: var(--text);
  }

  .progress {
    display: grid;
    gap: 10px;
    padding: 6px 2px;
  }

  .progress .button {
    justify-self: start;
  }

  progress {
    width: 100%;
    height: 10px;
    border: 0;
    border-radius: 5px;
    overflow: hidden;
    background: var(--panel-raised);
  }

  progress::-webkit-progress-bar {
    background: var(--panel-raised);
  }

  progress::-webkit-progress-value {
    background: var(--accent);
    transition: width 0.2s linear;
  }

  .reanalyze {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding-bottom: 4px;
  }

  .reanalyze p {
    width: 100%;
  }
</style>
