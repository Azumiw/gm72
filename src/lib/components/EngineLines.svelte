<script lang="ts">
  import type { Move } from '../api';
  import { formatSan, formatScore, t } from '../i18n/index.svelte';
  import { describeComparison, describeMove, describeSituation } from '../moveText';
  import { analysis } from '../stores/analysis.svelte';
  import { app } from '../stores/app.svelte';
  import ClassIcon from './ClassIcon.svelte';

  const details = $derived(app.settings?.settings.engine_details ?? false);
  const evaluation = $derived(analysis.position?.evaluation ?? null);
  const mateIn = $derived(evaluation?.score.kind === 'mate' ? Math.abs(evaluation.score.value) : 0);
  const played = $derived(analysis.testLine ? null : analysis.game?.moves[analysis.ply - 1]);
  const better = $derived(
    played?.class && played.class !== 'best'
      ? analysis.game?.positions[analysis.ply - 1]?.evaluation?.lines[0]?.moves[0]
      : undefined,
  );

  /** O número aparece nos lances das brancas e no primeiro da linha. */
  function numbering(move: Move, isFirst: boolean): string {
    if (!move.black) return `${move.number}.`;
    return isFirst ? `${move.number}…` : '';
  }
</script>

<section>
  {#if analysis.testLine}
    <div class="heading test">
      <strong>{t('test.title')}</strong>
      <button class="button" onclick={() => analysis.backToGame()}>{t('test.back')} <kbd>Esc</kbd></button>
    </div>
    <p class="tested">
      {#each analysis.testLine.moves as move, index (index)}
        <span class={{ current: index === analysis.testLine.index - 1 }}>{numbering(move, index === 0)} {formatSan(move.san)}</span>{' '}
      {/each}
    </p>
  {:else if played?.class}
    <div class="heading verdict">
      <ClassIcon moveClass={played.class} />
      <strong>{details ? `${played.number}${played.black ? '…' : '.'} ${formatSan(played.san)}` : describeMove(played)}</strong>
      <span title={t(`class.${played.class}_hint`)}>{t(`class.${played.class}`)}</span>
      {#if better}
        <button class="better" onclick={() => analysis.showBetterMove()} title={t('lines.show')}>
          {t('lines.better', { move: details ? formatSan(better.san) : describeMove(better) })}
        </button>
      {/if}
    </div>
  {/if}

  <div class="situation">
    <strong>{evaluation ? describeSituation(evaluation.situation, mateIn) : ''}</strong>
    <button aria-pressed={details} onclick={() => app.save({ engine_details: !details })}>
      {t(details ? 'lines.hide_details' : 'lines.show_details')}
    </button>
  </div>
  <h3>
    {t(analysis.position?.turn === 'black' ? 'lines.title_black' : 'lines.title_white')}
    {#if details && evaluation && evaluation.depth > 0}
      <span class="numbers">{t('lines.depth', { depth: evaluation.depth })}</span>
    {/if}
  </h3>
  <div class={['lines', { details }]}>
    {#if evaluation && evaluation.lines.length > 0}
      {#each evaluation.lines as line, rank (rank)}
        {const first = $derived(line.moves[0])}
        {#if first}
          <!-- Passar o mouse ou chegar com o Tab mostra a seta deste lance no tabuleiro. -->
          <div
            class="line"
            role="group"
            onpointerenter={() => analysis.showPreview(first)}
            onpointerleave={() => analysis.hidePreview()}
            onfocusin={() => analysis.showPreview(first)}
            onfocusout={() => analysis.hidePreview()}
          >
            <button class="suggestion" onclick={() => analysis.showEngineLine(line.moves, 1)} title={t('lines.show')}>
              <!-- "cg-wrap" traz as mesmas imagens de peça do tabuleiro. -->
              <span class="icon cg-wrap" aria-hidden="true"><piece class="{first.piece} {first.black ? 'black' : 'white'}"></piece></span>
              <span class="name">{describeMove(first)}</span>
              <span class={['comparison', { best: rank === 0 }]}>{describeComparison(line)}</span>
            </button>
            {#if details}
              <div class="continuation">
                <span class={['score numbers', { black: formatScore(line.score).startsWith('−') }]}>{formatScore(line.score)}</span>
                <div class="moves">
                  {#each line.moves as move, index (index)}
                    <button onclick={() => analysis.showEngineLine(line.moves, index + 1)} title={describeMove(move)}>
                      {numbering(move, index === 0)}
                      {formatSan(move.san)}
                    </button>
                  {/each}
                </div>
              </div>
            {/if}
          </div>
        {/if}
      {/each}
    {:else if evaluation}
      <p class="muted">{t('lines.game_over')}</p>
    {:else if analysis.testLine && !analysis.error}
      <p class="muted">{t('lines.thinking')}</p>
    {:else}
      <p class="muted">{t('lines.none')}</p>
    {/if}
  </div>
</section>

<style>
  section {
    display: grid;
    /* minmax(0, …) impede uma continuação longa de alargar o painel. */
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
  }

  .heading {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 8px;
    min-height: 34px;
  }

  .test {
    justify-content: space-between;
  }

  .test .button {
    padding: 6px 10px;
  }

  kbd {
    margin-left: 4px;
    padding: 1px 5px;
    border: 1px solid var(--border);
    border-radius: 4px;
    font: inherit;
    font-size: 11px;
  }

  .tested {
    max-height: 62px;
    overflow-y: auto;
    color: var(--text-muted);
    line-height: 1.5;
  }

  .tested .current {
    color: var(--text);
    font-weight: 700;
  }

  .better {
    margin-left: auto;
    padding: 4px 8px;
    border-radius: 6px;
    background: var(--panel-raised);
    font-weight: 600;
  }

  .better:hover {
    background: var(--panel-hover);
  }

  .situation {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 8px;
    font-size: 16px;
  }

  .situation button {
    flex: none;
    padding: 3px 6px;
    border-radius: 5px;
    color: var(--text-muted);
    font-size: 13px;
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .situation button:hover {
    background: var(--panel-raised);
    color: var(--text);
  }

  h3 {
    display: flex;
    justify-content: space-between;
    color: var(--text-muted);
    font-size: 13px;
    font-weight: 400;
  }

  /* Altura reservada: trocar de lance não faz o resto do painel pular. */
  .lines {
    min-height: 132px;
  }

  .lines.details {
    min-height: 207px;
  }

  .line {
    border-top: 1px solid var(--border);
  }

  .suggestion {
    display: grid;
    grid-template-columns: 30px minmax(0, 1fr);
    column-gap: 8px;
    align-items: center;
    width: 100%;
    min-height: 43px;
    padding: 3px 4px;
    line-height: 1.25;
    text-align: left;
  }

  .suggestion:hover {
    background: var(--panel-hover);
  }

  .icon {
    position: relative;
    grid-row: 1 / 3;
    width: 30px;
    height: 30px;
    border-radius: 5px;
    /* A cor da casa: sem ela, as peças pretas somem no painel escuro. */
    background: var(--square-dark);
  }

  .icon piece {
    inset: 0;
    width: auto;
    height: auto;
  }

  .name {
    align-self: end;
    font-weight: 600;
  }

  .comparison {
    align-self: start;
    color: var(--text-muted);
    font-size: 13px;
  }

  .comparison.best {
    color: var(--accent-hover);
  }

  .continuation {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 25px;
    padding-bottom: 3px;
  }

  .score {
    flex: none;
    width: 46px;
    border-radius: 4px;
    background: var(--eval-white);
    color: #262421;
    font-size: 12px;
    font-weight: 700;
    line-height: 20px;
    text-align: center;
  }

  .score.black {
    background: var(--eval-black);
    color: var(--eval-white);
  }

  .moves {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    /* O que não cabe some aos poucos, em vez de cortar um lance no meio. */
    mask-image: linear-gradient(to right, #000 calc(100% - 28px), transparent);
    white-space: nowrap;
  }

  .moves button {
    padding: 1px 3px;
    border-radius: 4px;
    color: var(--text-muted);
    font-size: 13px;
  }

  .moves button:hover {
    background: var(--panel-hover);
    color: var(--text);
  }
</style>
