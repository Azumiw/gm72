<script lang="ts">
  import type { Move } from '../api';
  import { describeError } from '../errors';
  import { formatSan, inLanguage, t } from '../i18n/index.svelte';
  import { describeMove, describeSituation } from '../moveText';
  import { coach } from '../stores/coach.svelte';
  import { trainer } from '../stores/trainer.svelte';
  import CoachComment from './CoachComment.svelte';
  import CommentParagraph from './CommentParagraph.svelte';
  import MoveChip from './MoveChip.svelte';
  import VerdictTag from './VerdictTag.svelte';

  const attempt = $derived(trainer.attempt);
  const wrongMove = $derived(attempt?.moves.at(-1));
  const verdict = $derived(attempt?.choice?.verdict ?? trainer.judgement?.verdict);
  const reply = $derived(trainer.judgement?.reply);
  const right = $derived(trainer.right);
  const rightMove = $derived(right?.moves.at(-1));
  const lastMove = $derived(trainer.current?.moves.at(-1));

  const situation = $derived.by(() => {
    const evaluation = trainer.current?.position.evaluation;
    if (!evaluation) return '';
    return describeSituation(evaluation.situation, evaluation.score.kind === 'mate' ? Math.abs(evaluation.score.value) : 0);
  });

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
        <span>{t('trainer.peek')}</span>
        <button class="button" onclick={() => trainer.backFromPeek()}>{t('trainer.back')}</button>
      </div>
    {/if}

    {#if trainer.phase === 'wrong' && attempt && wrongMove}
      <h2>{@render title(wrongMove)}</h2>
      {#if verdict}<div><VerdictTag {verdict} /></div>{/if}
      {#if attempt.comment}
        <CoachComment comment={attempt.comment} onmention={(path) => void trainer.showMention(attempt, path)} />
      {:else if trainer.engineBusy}
        <p>{t('coach.busy')}</p>
      {:else if trainer.thinking}
        <p>{t('coach.thinking')}</p>
      {:else if trainer.judgement}
        <p>{t(trainer.judgement.verdict === 'good' ? 'coach.good_mine' : 'coach.bad')}</p>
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
      {#if right?.comment && rightMove}
        <section class="right">
          <h3>{t('coach.right')} {@render title(rightMove)}</h3>
          <CommentParagraph
            segments={inLanguage(right.comment).text}
            onmention={(path) => void trainer.showMention(right, path)}
          />
        </section>
      {/if}

      {#if trainer.phase === 'done'}
        <h2>{t('trainer.done')}</h2>
        <p>{t('trainer.goal')}</p>
        {#if situation}<p>{t('trainer.now', { situation: situation.toLowerCase() })}</p>{/if}
        {#if trainer.missed.length > 0}
          <h3>{t('trainer.review')}</h3>
          <ul>{#each trainer.missed as move, index (index)}<li>{@render title(move)}</li>{/each}</ul>
        {:else}
          <p>{t('trainer.perfect')}</p>
        {/if}
        <div class="buttons">
          <button
            class="button primary main"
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
        {#if trainer.hint === 0}
          <p class="muted">{t('trainer.move_it')}</p>
        {:else if trainer.hint === 1}
          <p>{t('trainer.hint_piece')}</p>
        {:else if trainer.taught}
          <p><strong>{@render title(trainer.taught)}</strong></p>
        {/if}
        {#if trainer.hint < 2}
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

  .right {
    display: grid;
    gap: 6px;
    padding: 10px 12px;
    border-radius: var(--radius);
    background: var(--panel-raised);
  }

  .right h3 {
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

  ul {
    margin: 0;
    padding-left: 20px;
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
