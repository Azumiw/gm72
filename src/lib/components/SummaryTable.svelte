<script lang="ts">
  import type { Summary } from '../api';
  import { MOVE_CLASSES } from '../classIcons';
  import { formatAccuracy, formatScore, t } from '../i18n/index.svelte';
  import { analysis } from '../stores/analysis.svelte';
  import ClassIcon from './ClassIcon.svelte';

  let { summary }: { summary: Summary } = $props();
</script>

<table class="numbers">
  <thead>
    <tr>
      <th scope="col">{t('summary.accuracy')}</th>
      <th scope="col">{t('common.white')}</th>
      <th scope="col">{t('common.black')}</th>
    </tr>
  </thead>
  <tbody>
    <tr class="accuracy">
      <th scope="row">{t('summary.game')}</th>
      <td><b class="white">{formatAccuracy(summary.game.white)}</b></td>
      <td><b class="black">{formatAccuracy(summary.game.black)}</b></td>
    </tr>
    <tr class="accuracy">
      <th scope="row">{t('summary.opening')}</th>
      <td><b class="white">{formatAccuracy(summary.opening.white)}</b></td>
      <td><b class="black">{formatAccuracy(summary.opening.black)}</b></td>
    </tr>
    <tr>
      <th scope="row">{t('summary.opening_end')}</th>
      <td colspan="2">
        <button onclick={() => analysis.goTo(summary.opening_end_ply)}>{formatScore(summary.opening_end_score)}</button>
      </td>
    </tr>
    {#each MOVE_CLASSES as moveClass (moveClass)}
      <tr>
        <th scope="row"><span title={t(`class.${moveClass}_hint`)}><ClassIcon {moveClass} /> {t(`class.${moveClass}`)}</span></th>
        <td>{summary.white_counts[moveClass]}</td>
        <td>{summary.black_counts[moveClass]}</td>
      </tr>
    {/each}
  </tbody>
</table>

<style>
  table {
    width: 100%;
    border-collapse: collapse;
  }

  th,
  td {
    padding: 4px 6px;
    font-weight: 400;
    text-align: center;
  }

  thead th {
    padding-bottom: 6px;
    border-bottom: 1px solid var(--border);
    color: var(--text-muted);
    font-size: 13px;
    font-weight: 600;
  }

  th:first-child {
    text-align: left;
  }

  th span {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  td {
    width: 78px;
    font-weight: 600;
  }

  .accuracy b {
    display: inline-block;
    min-width: 54px;
    padding: 4px 6px;
    border-radius: 5px;
  }

  b.white {
    background: var(--eval-white);
    color: #262421;
  }

  b.black {
    background: var(--eval-black);
    color: var(--eval-white);
  }

  button {
    padding: 2px 10px;
    border-radius: 5px;
    background: var(--panel-raised);
    font-weight: 600;
  }

  button:hover {
    background: var(--panel-hover);
  }
</style>
