<script lang="ts">
  import * as api from '../api';
  import type { CommandError, HistoryEntry } from '../api';
  import { describeError, toCommandError } from '../errors';
  import { formatAccuracy, formatPgnDate, formatTimestamp, t } from '../i18n/index.svelte';
  import { analysis } from '../stores/analysis.svelte';
  import { app } from '../stores/app.svelte';
  import CostlyMistakes from './CostlyMistakes.svelte';

  let search = $state('');
  let entries = $state.raw<HistoryEntry[] | null>(null);
  let error = $state.raw<CommandError | null>(null);
  let confirming = $state<number | null>(null);
  let removed = $state(0);

  let latestSearch = 0;
  async function refresh(player: string) {
    const request = ++latestSearch;
    try {
      const found = await api.listHistory(player);
      if (request === latestSearch) entries = found;
    } catch (thrown) {
      error = toCommandError(thrown);
    }
  }
  $effect(() => void refresh(search));

  /** `ply` é a posição em que a partida abre. */
  async function open(id: number, ply = 0) {
    try {
      await analysis.openFromHistory(id);
      analysis.goTo(ply);
      app.tab = 'game';
    } catch (thrown) {
      error = toCommandError(thrown);
    }
  }

  async function remove(id: number) {
    confirming = null;
    try {
      await api.deleteFromHistory(id);
      removed++;
    } catch (thrown) {
      error = toCommandError(thrown);
    }
    await refresh(search);
  }
</script>

<section class="page history">
  <h1>{t('history.title')}</h1>
  <!-- Refeito quando uma partida é excluída. -->
  {#key removed}<CostlyMistakes onopen={(move) => void open(move.game, move.ply)} />{/key}
  <input class="field" type="search" bind:value={search} placeholder={t('history.search')} aria-label={t('history.search')} />
  {#if error}<p class="message" role="alert">{describeError(error)}</p>{/if}
  {#if entries && entries.length > 0}
    <table>
      <thead>
        <tr>
          <th scope="col">{t('history.players')}</th>
          <th scope="col">{t('history.date')}</th>
          <th scope="col">{t('history.result')}</th>
          <th scope="col">{t('history.accuracy')}</th>
          <th scope="col">{t('history.analyzed_at')}</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        {#each entries as entry (entry.id)}
          <tr>
            <td class="players">
              <button onclick={() => open(entry.id)} title={t('history.open')}>
                <span>{entry.white || t('common.white')}</span>
                <span>{entry.black || t('common.black')}</span>
              </button>
            </td>
            <td class="numbers">{formatPgnDate(entry.date) || '–'}</td>
            <td class="numbers">{entry.result || '–'}</td>
            <td class="numbers">
              <div>{formatAccuracy(entry.white_accuracy)}</div>
              <div>{formatAccuracy(entry.black_accuracy)}</div>
            </td>
            <td class="numbers">
              <div>{formatTimestamp(entry.analyzed_at)}</div>
              <div class="muted">{t(`quality.${entry.quality}`)}</div>
            </td>
            <td class="actions">
              {#if confirming === entry.id}
                <span>{t('history.confirm')}</span>
                <button class="button danger" onclick={() => remove(entry.id)}>{t('history.delete')}</button>
                <button class="button" onclick={() => (confirming = null)}>{t('common.cancel')}</button>
              {:else}
                <button class="button" onclick={() => (confirming = entry.id)}>{t('history.delete')}</button>
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  {:else if entries}
    <p class="muted">{t(search.trim() ? 'history.no_results' : 'history.empty')}</p>
  {/if}
</section>

<style>
  .history {
    --page-width: 900px;
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  th,
  td {
    padding: 8px;
    border-bottom: 1px solid var(--border);
    line-height: 1.45;
    text-align: left;
  }

  th {
    color: var(--text-muted);
    font-size: 13px;
  }

  td:not(.players, .actions) {
    white-space: nowrap;
  }

  .players {
    width: 40%;
  }

  .players button {
    display: grid;
    width: 100%;
    padding: 4px 6px;
    border-radius: 5px;
    font-weight: 600;
    line-height: inherit;
    text-align: left;
    overflow-wrap: anywhere;
  }

  .players button:hover {
    background: var(--panel-hover);
  }

  .actions {
    text-align: right;
  }

  .actions span {
    display: block;
    margin-bottom: 4px;
    font-size: 13px;
  }

  .actions .button {
    padding: 5px 10px;
    font-size: 13px;
  }

  .danger {
    background: var(--danger-background);
    color: var(--danger);
  }
</style>
