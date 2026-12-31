<script lang="ts">
  import type { Move } from '../api';
  import { describeError } from '../errors';
  import { t } from '../i18n/index.svelte';
  import { play } from '../stores/play.svelte';
  import MoveChip from './MoveChip.svelte';
  import NewGameSetup from './NewGameSetup.svelte';
  import NavigationButtons from './NavigationButtons.svelte';
  import OpponentMove from './OpponentMove.svelte';

  /** A ação que espera um "sim": as duas encerram a partida. */
  let { confirming = $bindable() }: { confirming: 'resign' | 'leave' | null } = $props();
  const asking = $derived(play.underway ? (play.pending ? 'replace' : confirming) : null);

  const lastMove = $derived(play.current?.moves.at(-1));
  /** Os lances da abertura já estavam no tabuleiro: ninguém acabou de jogá-los. */
  const begun = $derived((play.current?.moves.length ?? 0) > (play.start?.length ?? 0));
  const outcome = $derived(!play.end ? null : play.end.winner === null ? 'draw' : play.end.winner === play.side ? 'won' : 'lost');

  function confirm() {
    if (asking === 'replace') void play.replace();
    else if (asking === 'leave') play.leave();
    else play.resign();
    confirming = null;
  }

  function keepPlaying() {
    confirming = play.pending = null;
  }

  /** Um par de lances por linha. */
  const rows = $derived.by(() => {
    const result: { number: number; cells: { move: Move; count: number }[] }[] = [];
    play.current?.moves.forEach((move, index) => {
      if (!move.black) result.push({ number: move.number, cells: [] });
      result.at(-1)?.cells.push({ move, count: index + 1 });
    });
    return result;
  });

  let line = $state<HTMLElement>();
  $effect(() => {
    void play.view;
    line?.querySelector('.current')?.scrollIntoView({ block: 'nearest' });
  });
</script>

<aside>
  <div class="content" aria-live="polite">
    {#if play.error}
      <p class="message" role="alert">{describeError(play.error)}</p>
      {#if play.waiting}<button class="button main" onclick={() => void play.resume()}>{t('play.retry')}</button>{/if}
    {/if}

    {#if play.peek}
      <div class="notice">
        <span>{t('play.peek')}</span>
        <button class="button" onclick={() => play.backFromPeek()}>{t('play.peek_back')}</button>
      </div>
    {/if}

    {#if play.phase === 'setup' && !play.fromLesson}
      <NewGameSetup />
    {:else if play.phase === 'setup'}
      <h2 id="strength">{t('play.title')}</h2>
      <p>{t('play.intro')}</p>
      <div class="levels" role="radiogroup" aria-labelledby="strength">
        {#each ['newcomer', 'beginner', 'intermediate', 'hard'] as const as strength (strength)}
          <button class="option" role="radio" aria-checked={play.strength === strength} onclick={() => (play.strength = strength)}>
            <span class="words">
              <strong>{t(`play.${strength}`)}</strong>
              <span class="muted">{t(`play.${strength}_hint`)}</span>
            </span>
          </button>
        {/each}
      </div>
    {:else if asking}
      <h2>{t(`play.confirm_${asking}`)}</h2>
      <p>{t(asking === 'resign' && !play.canAnalyze ? 'play.confirm_resign_early' : `play.confirm_${asking}_text`)}</p>
      <div class="buttons">
        <button class="button primary main" onclick={keepPlaying}>{t('play.keep_playing')}</button>
        <button class="button main" onclick={confirm}>{t(asking === 'leave' ? 'play.leave' : asking === 'replace' ? 'play.replace' : 'play.resign')}</button>
      </div>
    {:else if play.end && outcome}
      <h2>{t(`play.${outcome}`)}</h2>
      <p>{t(play.end.reason === 'time' ? `play.reason_time_${outcome}` : `play.reason_${play.end.reason}`)}</p>
      {#if play.canAnalyze}<p class="muted">{t('play.analyze_hint')}</p>{/if}
      <div class="buttons">
        {#if play.canAnalyze}
          <button class="button primary main" onclick={() => void play.analyze()}>{t('play.analyze')}</button>
        {/if}
        <button class={['button main', { primary: !play.canAnalyze }]} onclick={() => void play.begin()}>
          {t(play.fromLesson ? 'play.again' : 'play.again_new')}
        </button>
        <button class="button main" onclick={() => play.leave()}>{t(play.fromLesson ? 'play.back' : 'play.change')}</button>
      </div>
    {:else}
      {#if play.phase === 'theirs'}
        <h2>{t('play.their_turn')}</h2>
        <p class="muted">{t('play.thinking')}</p>
      {:else}
        <h2>{t('trainer.your_turn')}</h2>
        {#if begun && lastMove}
          <OpponentMove label={t('play.they_played')} move={lastMove} />
        {:else}
          <p class="muted">{t('play.first_move')}</p>
        {/if}
      {/if}
      <div class="buttons">
        <button class="button main" disabled={!play.canTakeBack} onclick={() => void play.takeBack()}>{t('play.take_back')}</button>
        <button class="button main" onclick={() => (confirming = 'resign')}>{t('play.resign')}</button>
      </div>
      {#if play.clock}<p class="note muted">{t('play.clock_rules')}</p>{/if}
    {/if}
  </div>

  {#if play.phase === 'setup'}
    <button class="button primary main" disabled={!play.current} onclick={() => void play.begin()}>{t('play.begin')}</button>
  {/if}

  {#if play.current && play.view && (play.phase !== 'setup' || play.fromLesson)}
    <section>
      <h3>{t('move.list')}</h3>
      <div class="list" bind:this={line}>
        {#each rows as row (row.number)}
          <div class="row">
            <span class="number numbers">{row.number}.</span>
            {#each row.cells as { move, count } (count)}
              <MoveChip plain {move} current={count === play.view.moves.length} onclick={() => void play.look(count)} />
            {/each}
          </div>
        {/each}
      </div>
    </section>
    {#if play.phase !== 'setup'}
      <NavigationButtons
        atStart={play.view.moves.length === 0}
        atEnd={play.peek === null}
        onfirst={() => void play.look(0)}
        onprevious={() => play.step(-1)}
        onnext={() => play.step(1)}
        onlast={() => play.backFromPeek()}
      />
    {/if}
  {/if}
</aside>

<style>
  aside {
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-height: 0;
    padding: 14px;
    border-radius: 12px;
    background: var(--panel);
  }

  .content {
    display: grid;
    align-content: start;
    flex: 0 1 auto;
    gap: 12px;
    min-height: 120px;
    overflow-y: auto;
    font-size: 16px;
    line-height: 1.6;
  }

  /* A lista fica com o espaço que sobra e rola sozinha. */
  section {
    display: flex;
    flex-direction: column;
    flex: 1 1 0;
    min-height: 110px;
  }

  h2 {
    font-size: 19px;
    line-height: 1.3;
  }

  h3 {
    margin-bottom: 4px;
    color: var(--text-muted);
    font-size: 13px;
  }

  .levels {
    display: grid;
    gap: 8px;
    /* O contorno da opção escolhida não pode ser cortado pela rolagem. */
    padding: 2px;
    line-height: 1.4;
  }

  .levels .option {
    background: var(--panel-raised);
  }

  .levels .option:hover {
    background: var(--panel-hover);
  }

  .notice {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 6px 6px 6px 12px;
    border-radius: var(--radius);
    background: var(--detour);
    font-size: 14px;
    font-weight: 600;
    line-height: 1.35;
  }

  .notice .button {
    flex: none;
    padding: 6px 10px;
    font-size: 14px;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }

  .main {
    justify-self: start;
    font-size: 15px;
  }

  .main:disabled {
    opacity: 0.5;
  }

  .note {
    font-size: 13px;
    line-height: 1.45;
  }

  .list {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
  }

  .row {
    display: grid;
    grid-template-columns: 34px 1fr 1fr;
    align-items: center;
    justify-items: start;
    padding: 2px 0;
  }

  .row:nth-child(even) {
    background: rgb(255 255 255 / 3%);
  }

  .number {
    padding-left: 6px;
    color: var(--text-muted);
    font-size: 13px;
  }
</style>
