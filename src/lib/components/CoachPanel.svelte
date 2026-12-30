<script lang="ts">
  import type { Move } from '../api';
  import { describeError } from '../errors';
  import { formatSan, formatShare, inLanguage, t } from '../i18n/index.svelte';
  import { describeMove, describeSituation } from '../moveText';
  import { coach } from '../stores/coach.svelte';
  import { play } from '../stores/play.svelte';
  import { trainer } from '../stores/trainer.svelte';
  import CoachComment from './CoachComment.svelte';
  import MoveChip from './MoveChip.svelte';
  import NavigationButtons from './NavigationButtons.svelte';
  import SquareText from './SquareText.svelte';
  import VerdictTag from './VerdictTag.svelte';

  const view = $derived(coach.view);
  // Durante um desvio da pessoa, o passo da aula fica guardado, mas não aparece.
  const step = $derived(coach.branch ? null : coach.current);
  const lastMove = $derived(view?.moves.at(-1));
  const choice = $derived(view?.choice);
  const judgement = $derived(coach.branch?.judgement);
  const reply = $derived(judgement?.reply);
  // Numa resposta à pergunta, mostrar o lance melhor entregaria a solução.
  const better = $derived(coach.branch?.answer ? null : judgement?.better);

  /** Só marca o que ajuda: na linha principal, a etiqueta desviaria a atenção da explicação. */
  const verdict = $derived.by(() => {
    const found = choice?.verdict ?? judgement?.verdict;
    if (!found || found === 'taught' || step?.kind === 'move') return null;
    const mine = lastMove?.black === (coach.lesson?.side === 'black');
    return found === 'good' && !mine ? null : found;
  });
  /** No Coach ainda não se treinou nada. Só numa pergunta há um lance esperado. */
  const goodLabel = $derived(verdict !== 'good' ? undefined : t(coach.branch?.answer ? 'coach.good_other' : 'verdict.good_move'));
  const situation = $derived.by(() => {
    const evaluation = judgement?.evaluation;
    if (!evaluation) return '';
    return describeSituation(evaluation.situation, evaluation.score.kind === 'mate' ? Math.abs(evaluation.score.value) : 0);
  });

  const others = $derived(!view || coach.branch?.answer || step?.kind === 'ask' || step?.kind === 'intro' || step?.kind === 'end' ? [] : view.instead);
  const continuations = $derived(coach.branch ? (view?.next ?? []) : []);
  const startPly = $derived(coach.lesson?.start_ply ?? 0);
  const branchStart = $derived(step?.kind === 'detour' ? step.base : null);

  /** Depois do último capítulo, o caminho natural é treinar. */
  function practice() {
    const { lesson, side } = coach;
    coach.close();
    if (lesson) void trainer.start(lesson.opening, side);
  }

  /** A partida segue da posição em que a aula acabou. */
  function keepPlaying() {
    const { lesson, view } = coach;
    if (lesson && view) void play.prepare(view.moves.map((move) => move.uci), lesson.side);
  }

  let explanation: HTMLElement;
  let line = $state<HTMLElement>();
  $effect(() => {
    // Cada lance começa a ser lido do alto.
    void view;
    void step;
    explanation.scrollTop = 0;
    line?.querySelector('.current')?.scrollIntoView({ block: 'nearest' });
  });
</script>

{#snippet heading(move: Move)}
  <div class="heading">
    <h2>{describeMove(move)} <span class="san">{formatSan(move.san)}</span></h2>
    {#if verdict}<VerdictTag {verdict} label={goodLabel} />{/if}
  </div>
{/snippet}

<aside>
  <div class="explanation" bind:this={explanation} aria-live="polite">
    {#if coach.error}<p class="message" role="alert">{describeError(coach.error)}</p>{/if}

    {#if coach.isAside}
      <div class="aside">
        <span>{t('coach.detour')}</span>
        <button class="button" onclick={() => coach.toMainLine()}>
          {t(coach.branch?.answer ? 'coach.try_again' : 'coach.to_main')}
        </button>
      </div>
    {/if}

    {#if step?.kind === 'intro'}
      <h2>{t('coach.intro')}</h2>
      {#each step.text as text (text.en)}<p><SquareText text={inLanguage(text)} /></p>{/each}
      <p class="muted">{t('coach.intro_hint')}</p>
    {:else if step?.kind === 'ask'}
      <h2>{t('coach.your_turn')}</h2>
      <p><SquareText text={inLanguage(step.question)} /></p>
      <p class="hint">{t('coach.ask_hint')}</p>
      <button class="button answer" onclick={() => coach.next()}>{t('coach.show_answer')}</button>
    {:else if step?.kind === 'back' && lastMove}
      <h2>{t('coach.back')}</h2>
      <p>{t('coach.back_text')}</p>
      {@render heading(lastMove)}
    {:else if step?.kind === 'end'}
      <h2>{t('coach.end')}</h2>
      <ol>{#each step.ideas as idea (idea.en)}<li><SquareText text={inLanguage(idea)} /></li>{/each}</ol>
      <h2>{t('coach.setup')}</h2>
      <p><SquareText text={inLanguage(step.setup)} /></p>
      <h2>{t('coach.plan')}</h2>
      <p><SquareText text={inLanguage(step.plan)} /></p>
      <div class="actions">
        {#if coach.nextChapter}
          <button class="button primary" onclick={() => void coach.open(coach.lesson!.opening, coach.nextChapter!.id)}>
            {t('coach.next_chapter')}
          </button>
        {/if}
        {#if !coach.nextChapter}
          <button class="button primary" onclick={practice}>{t('trainer.start')}</button>
        {/if}
        <button class="button" onclick={keepPlaying}>{t('play.continue')}</button>
        <button class="button" onclick={() => coach.goTo(0)}>{t('coach.repeat')}</button>
      </div>
    {:else if view && lastMove}
      {#if coach.solved}<p class="right">{t('coach.right')}</p>{/if}
      {@render heading(lastMove)}
      {#if step?.kind === 'detour' && step.entry.move.uci === lastMove.uci}
        <p class="muted">{t('coach.detour_why', { share: formatShare(step.entry.beginners) })}</p>
      {/if}
      {#if view.comment}
        <CoachComment comment={view.comment} onmention={(path) => coach.showMention(path)} />
      {:else}
        <p class="muted">{t('coach.outside')}</p>
        {#if coach.engineBusy}
          <p>{t('coach.busy')}</p>
        {:else if coach.thinking}
          <p>{t('coach.thinking')}</p>
        {:else if judgement}
          <p>
            {#if judgement.verdict === 'good'}
              {t('coach.good')}
            {:else}
              {t('coach.bad')}
            {/if}
            {situation}.
          </p>
          {#if reply}
            <p>{t('coach.reply')} {describeMove(reply)} <MoveChip inline move={reply} onclick={() => coach.showNext(reply.uci)} /></p>
          {/if}
          {#if better}
            <p>{t('coach.better')} {describeMove(better)} <MoveChip inline move={better} onclick={() => coach.showInstead(better.uci)} /></p>
          {/if}
        {/if}
      {/if}
    {/if}
  </div>

  {#if view}
    <section>
      <h3>{t('coach.line')}</h3>
      <div class="chips line" bind:this={line}>
        {#each view.moves as move, index (index)}
          <!-- O número fica junto do lance, para não sobrar sozinho no fim da linha. -->
          <span class={{ branched: branchStart !== null && index >= branchStart }}>
            {#if !move.black}<span class="number numbers">{move.number}.</span>{/if}
            <MoveChip plain {move} current={index === view.moves.length - 1} onclick={() => coach.goToMove(Math.max(index + 1, startPly))} />
          </span>
        {/each}
      </div>
    </section>
    {#if others.length > 0}
      <section>
        <h3>{t('coach.instead')}</h3>
        <div class="chips">
          {#each others as other (other.move.uci)}
            <MoveChip move={other.move} verdict={other.verdict} onclick={() => coach.showInstead(other.move.uci)} />
          {/each}
        </div>
      </section>
    {/if}
    {#if continuations.length > 0}
      <section>
        <h3>{t('coach.continue')}</h3>
        <div class="chips">
          {#each continuations as other (other.move.uci)}
            <MoveChip move={other.move} onclick={() => coach.showNext(other.move.uci)} />
          {/each}
        </div>
      </section>
    {/if}
  {/if}

  <NavigationButtons
    labels={{ first: t('coach.first'), previous: t('coach.previous'), next: t('coach.next'), last: t('coach.last') }}
    atStart={coach.atStart}
    atEnd={coach.atEnd}
    onfirst={() => coach.goTo(0)}
    onprevious={() => coach.previous()}
    onnext={() => coach.next()}
    onlast={() => coach.goTo((coach.lesson?.steps.length ?? 1) - 1)}
  />
  <p class="note">{t('openings.ai_note')}</p>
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

  .explanation {
    display: grid;
    align-content: start;
    flex: 1 1 0;
    gap: 12px;
    min-height: 120px;
    overflow-y: auto;
    font-size: 16px;
    line-height: 1.6;
    user-select: text;
  }

  h2 {
    font-size: 19px;
    line-height: 1.3;
  }

  section h3 {
    margin-bottom: 6px;
    color: var(--text-muted);
    font-size: 13px;
  }

  .heading {
    display: grid;
    justify-items: start;
    gap: 6px;
  }

  .san {
    color: var(--text-muted);
    font-size: 14px;
    font-weight: 400;
  }

  .aside {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 6px 6px 6px 12px;
    border-radius: var(--radius);
    background: var(--detour);
    font-size: 14px;
    font-weight: 600;
  }

  .aside .button {
    padding: 6px 10px;
    font-size: 14px;
  }

  .hint {
    font-weight: 600;
  }

  .right {
    color: var(--accent);
    font-weight: 700;
  }

  .answer {
    justify-self: start;
    font-size: 15px;
  }

  ol {
    display: grid;
    gap: 6px;
    margin: 0;
    padding-left: 22px;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    padding: 4px 0;
    font-size: 15px;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 5px;
    max-height: 108px;
    overflow-y: auto;
    font-size: 14px;
  }

  .line {
    gap: 1px 3px;
  }

  .line > span {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    white-space: nowrap;
  }

  .number {
    color: var(--text-muted);
    font-size: 13px;
  }

  .branched {
    border-radius: 6px;
    box-shadow: 0 0 0 1px var(--detour-line);
  }

  .note {
    color: var(--text-muted);
    font-size: 12px;
    text-align: center;
  }
</style>
