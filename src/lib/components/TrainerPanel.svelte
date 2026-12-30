<script lang="ts">
  import type { Evaluation, Move } from '../api';
  import { describeError } from '../errors';
  import { formatSan, inLanguage, t } from '../i18n/index.svelte';
  import { describeMove, describeSituation, openingResult } from '../moveText';
  import { coach } from '../stores/coach.svelte';
  import { play } from '../stores/play.svelte';
  import { trainer } from '../stores/trainer.svelte';
  import CoachComment from './CoachComment.svelte';
  import CommentParagraph from './CommentParagraph.svelte';
  import MoveChip from './MoveChip.svelte';
  import TrainingReview from './TrainingReview.svelte';
  import VerdictTag from './VerdictTag.svelte';

  const attempt = $derived(trainer.attempt);
  const wrongMove = $derived(attempt?.moves.at(-1));
  const verdict = $derived(attempt?.choice?.verdict ?? trainer.judgement?.verdict);
  const reply = $derived(trainer.judgement?.reply);
  const accepted = $derived(trainer.accepted);
  const acceptedMove = $derived(accepted?.view.moves.at(-1));
  const lastMove = $derived(trainer.current?.moves.at(-1));

  const final = $derived(trainer.current?.position.evaluation);
  const result = $derived(final ? openingResult(final.situation, trainer.side) : null);

  const situationOf = ({ situation, score }: Evaluation) =>
    describeSituation(situation, score.kind === 'mate' ? Math.abs(score.value) : 0);

  /** Depois de um mate não há como seguir. */
  const canKeepPlaying = $derived(Object.keys(trainer.current?.position.destinations ?? {}).length > 0);

  function keepPlaying(): void {
    if (!trainer.current) return;
    // O nível do treino é o palpite; dá para trocar antes de começar.
    play.strength = trainer.level;
    void play.prepare(trainer.current.moves.map((move) => move.uci), trainer.side);
  }

  function showProgress(): void {
    coach.mode = 'progress';
    trainer.leave();
  }

  let explanation: HTMLElement;
  $effect(() => {
    // Cada resposta começa a ser lida do alto.
    void trainer.current;
    void trainer.attempt;
    explanation.scrollTop = 0;
  });
</script>

{#snippet title(move: Move)}
  {describeMove(move)} <span class="san">{formatSan(move.san)}</span>
{/snippet}

<aside>
  <div class="explanation" bind:this={explanation} aria-live="polite">
    {#if trainer.error}<p class="message" role="alert">{describeError(trainer.error)}</p>{/if}

    {#if trainer.peek}
      <div class="notice">
        <span>{t(trainer.phase === 'done' ? 'trainer.peek_done' : 'trainer.peek')}</span>
        <button class="button" onclick={() => trainer.backFromPeek()}>{t(trainer.phase === 'done' ? 'trainer.back_done' : 'trainer.back')}</button>
      </div>
    {/if}

    {#if trainer.phase === 'wrong' && attempt && wrongMove}
      <h2>{@render title(wrongMove)}</h2>
      {#if verdict}<div><VerdictTag {verdict} /></div>{/if}
      {#if attempt.comment}
        <CoachComment comment={attempt.comment} onmention={(path) => void trainer.showMention(attempt, path)} />
      {:else if trainer.judgement}
        <p>{t('coach.bad')}</p>
        {#if reply}
          <p>
            {t('coach.reply')}
            {describeMove(reply)}
            <MoveChip inline move={reply} onclick={() => void trainer.showMention(attempt, [wrongMove.uci, reply.uci])} />
          </p>
        {/if}
      {/if}
      <button class="button primary main" onclick={() => trainer.tryAgain()}>{t('coach.try_again')}</button>
    {:else}
      {#if accepted && acceptedMove}
        <section class={['accepted', { taught: accepted.verdict === 'taught' }]}>
          <h3>{accepted.verdict === 'taught' ? t('coach.right') : ''} {@render title(acceptedMove)}</h3>
          {#if accepted.verdict !== 'taught'}
            <!-- Fora da aula não há um lance treinado com que comparar. -->
            <div><VerdictTag verdict={accepted.verdict} label={accepted.view.choice || accepted.verdict !== 'good' ? undefined : t('verdict.good_move')} /></div>
          {/if}
          {#if accepted.verdict !== 'taught' && accepted.verdict !== 'good'}
            {#if trainer.phase !== 'done'}<p class="muted">{t('trainer.later')}</p>{/if}
          {:else if accepted.view.comment}
            <CommentParagraph
              segments={inLanguage(accepted.view.comment).text}
              onmention={(path) => void trainer.showMention(accepted.view, path)}
            />
          {/if}
        </section>
      {/if}

      {#if trainer.phase === 'done'}
        <h2>{t(result ? `trainer.result_${result}` : 'trainer.done')}</h2>
        {#if trainer.stopped}<p>{t('trainer.stopped')}</p>{/if}
        {#if final && result}
          <p>{t(`trainer.result_${result}_text`)}</p>
          <p class="muted">{t('trainer.now', { situation: situationOf(final).toLowerCase() })}</p>
        {/if}
        {#if trainer.review.length > 0}
          <TrainingReview entries={trainer.review} />
        {:else if trainer.total > 0}
          <p>{t('trainer.perfect')}</p>
        {/if}
        {#if canKeepPlaying}
          <p>{t(result === 'winning' || result === 'clear' || result === 'slight' ? 'play.invite_better' : 'play.invite')}</p>
        {/if}
        <div class="buttons">
          {#if canKeepPlaying}
            <button class="button primary main" onclick={keepPlaying}>{t('play.continue')}</button>
          {/if}
          <button
            class={['button main', { primary: !canKeepPlaying }]}
            onclick={() => void trainer.start(trainer.opening!, trainer.side, trainer.reviewing)}
          >
            {t('trainer.again')}
          </button>
          <button class="button main" onclick={showProgress}>{t('trainer.see_progress')}</button>
        </div>
      {:else if trainer.phase === 'theirs'}
        <p class="muted">{t('trainer.waiting')}</p>
      {:else}
        <h2>{t('trainer.your_turn')}</h2>
        {#if lastMove}<p>{t('trainer.they_played')}: <strong>{@render title(lastMove)}</strong></p>{/if}
        {#if trainer.outside && !trainer.taught}<p class="muted">{t('trainer.outside')}</p>{/if}
        {#if trainer.hint === 0}
          <p class="muted">{t('trainer.move_it')}</p>
        {:else if trainer.hint === 1}
          <p>{t('trainer.hint_piece')}</p>
        {:else if trainer.suggested}
          <p><strong>{@render title(trainer.suggested)}</strong></p>
        {/if}
        {#if trainer.hint < 2 && trainer.suggested}
          <button class="button main" onclick={() => trainer.showHint()}>
            {t(trainer.hint === 0 ? 'trainer.hint' : 'coach.show_answer')}
          </button>
        {/if}
      {/if}
    {/if}
  </div>

  {#if trainer.view}
    <section>
      <h3 class="label">{t('coach.line')}</h3>
      <div class="line">
        {#each trainer.view.moves as move, index (index)}
          <span>
            {#if !move.black}<span class="number numbers">{move.number}.</span>{/if}
            <MoveChip plain {move} current={index === trainer.view.moves.length - 1} onclick={() => void trainer.showMove(index + 1)} />
          </span>
        {/each}
      </div>
    </section>
  {/if}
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

  h3 {
    font-size: 15px;
  }

  .san {
    color: var(--text-muted);
    font-size: 14px;
    font-weight: 400;
  }

  .accepted {
    display: grid;
    gap: 6px;
    padding: 10px 12px;
    border-radius: var(--radius);
    background: var(--panel-raised);
  }

  .accepted.taught h3 {
    color: var(--accent);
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

  .label {
    margin-bottom: 4px;
    color: var(--text-muted);
    font-size: 13px;
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 1px 3px;
    font-size: 14px;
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

  .note {
    color: var(--text-muted);
    font-size: 12px;
    text-align: center;
  }
</style>
