<script lang="ts">
  import { describeError } from '../errors';
  import { inLanguage, t } from '../i18n/index.svelte';
  import { describeMove } from '../moveText';
  import { coach } from '../stores/coach.svelte';
  import { guided, HINT_MOVE, HINT_PIECE, HINT_TEXT, type Part } from '../stores/guided.svelte';
  import { play } from '../stores/play.svelte';
  import { trainer } from '../stores/trainer.svelte';
  import CoachComment from './CoachComment.svelte';
  import MoveText from './MoveText.svelte';
  import OpponentMove from './OpponentMove.svelte';
  import SquareText from './SquareText.svelte';
  import VerdictTag from './VerdictTag.svelte';

  const lesson = $derived(guided.guided);
  const attempt = $derived(guided.attempt);
  const total = $derived(lesson?.moves.length ?? 0);
  const theirColor = $derived(guided.lesson?.side === 'black' ? 'white' : 'black');
  /** A tarefa do lance mostrado, em "Assistir", ou do que a pessoa vai jogar. */
  const taskIndex = $derived.by(() => {
    if (guided.part === 'watch') return guided.shown?.task ?? null;
    return guided.part === 'help' ? (lesson?.moves[guided.index]?.task ?? null) : null;
  });
  const lastMove = $derived(guided.base?.moves.at(-1));
  /** Mostrar o lance várias vezes é sinal de que vale repetir. */
  const shouldRepeat = $derived(guided.revealed >= 2);

  const verdict = $derived(attempt?.view.choice?.verdict ?? attempt?.judgement?.verdict);
  /** Um comentário que cita o lance da aula entregaria a resposta antes da nova tentativa. */
  const safeComment = $derived.by(() => {
    const comment = attempt?.view.comment;
    const answer = guided.expected?.uci;
    if (!comment || attempt?.mistake) return null;
    const { text, care, more } = comment.pt;
    const reveals = [...text, ...(care ?? []), ...(more ?? [])].some((part) => part.kind === 'mention' && part.move.uci === answer);
    return reveals ? null : comment;
  });

  let expanded = $state(false);
  let explanation: HTMLElement;
  $effect(() => {
    // Cada lance começa do alto e com a frase curta.
    void guided.part;
    void guided.index;
    void attempt;
    expanded = false;
    explanation.scrollTop = 0;
  });
  $effect(() => {
    // Numa janela pequena, o botão de continuar ficaria escondido embaixo.
    if (guided.phase === 'because') explanation.scrollTop = explanation.scrollHeight;
  });

  function practice(): void {
    const { lesson } = guided;
    coach.close();
    if (lesson) void trainer.start(lesson.opening, lesson.side);
  }

  function keepPlaying(): void {
    const { lesson, base } = guided;
    if (lesson && base) void play.prepare(base.moves.map((move) => move.uci), lesson.side);
  }
</script>

{#snippet task(index: number)}
  <p class="task"><span class="numbers">{t('guided.task', { number: index + 1 })}</span> <strong>{inLanguage(lesson!.tasks[index]!.name)}</strong></p>
{/snippet}

<!-- Um quadro, e não só um botão: seguir em frente não pode parecer repetir. -->
{#snippet nextPart(part: Part, text: string)}
  <section class="next">
    <p class="muted">{t('guided.next_part', { part: guided.parts.indexOf(part) + 1, total: guided.parts.length })}</p>
    <h3>{t(`guided.part_${part}`)}</h3>
    <p>{text}</p>
    <button class="button primary main" onclick={() => guided.goTo(part)}>{t('guided.go_next')}</button>
  </section>
{/snippet}

{#snippet hints(askLabel: string)}
  {#if guided.hint >= HINT_TEXT && guided.hintText}<p class="hint"><SquareText text={inLanguage(guided.hintText)} /></p>{/if}
  {#if guided.hint === HINT_PIECE}<p class="hint">{t('trainer.hint_piece')}</p>{/if}
  {#if guided.hint === HINT_MOVE && guided.expected}<p class="hint"><strong><MoveText move={guided.expected} /></strong></p>{/if}
  {#if guided.hint < HINT_MOVE}
    <button class="button main" onclick={() => guided.showHint()}>
      {guided.hint === 0 ? askLabel : t(guided.hint === HINT_TEXT ? 'guided.hint_piece' : 'coach.show_answer')}
    </button>
  {/if}
{/snippet}

<aside>
  <nav aria-label={t('guided.parts')}>
    <div class="bars">
      {#each guided.parts as part (part)}
        <button
          class={{ current: part === guided.part, before: guided.parts.indexOf(part) < guided.parts.indexOf(guided.part) }}
          aria-label={t(`guided.part_${part}`)}
          aria-current={part === guided.part ? 'step' : undefined}
          title={t(`guided.part_${part}`)}
          onclick={() => guided.goTo(part)}
        ></button>
      {/each}
    </div>
    <p class="muted">
      {t('guided.part', { part: guided.parts.indexOf(guided.part) + 1, total: guided.parts.length, name: t(`guided.part_${guided.part}`) })}
    </p>
  </nav>

  <div class="explanation" bind:this={explanation} aria-live="polite">
    {#if guided.error}<p class="message" role="alert">{describeError(guided.error)}</p>{/if}

    {#if guided.peek}
      {const seen = $derived(guided.peek.moves.at(-1))}
      <div class="notice">
        <span>{t('guided.peek')}</span>
        <button class="button" onclick={() => guided.backFromPeek()}>{t('guided.back')}</button>
      </div>
      {#if seen}<h2><MoveText move={seen} /></h2>{/if}
      {#if guided.peek.comment}
        {const peeked = $derived(guided.peek)}
        <CoachComment comment={guided.peek.comment} onmention={(path) => void guided.showMention(peeked, path)} />
      {/if}
    {:else if !lesson}
      <!-- A aula está fechando. -->
    {:else if guided.part === 'goal'}
      <h2>{inLanguage(lesson.goal)}</h2>
      <ol>
        {#each lesson.tasks as { text } (text.en)}<li><SquareText text={inLanguage(text)} /></li>{/each}
      </ol>
      {#if lesson.watch}
        <button class="button primary main" onclick={() => guided.goTo('watch')}>{t(lesson.new_from > 0 ? 'guided.start_changes' : 'guided.start_watching')}</button>
      {:else}
        <button class="button primary main" onclick={() => guided.goTo('help')}>{t('guided.start_trying')}</button>
      {/if}
    {:else if guided.part === 'watch' && guided.shown}
      {const shown = $derived(guided.shown)}
      {const played = $derived(shown.view.moves.at(-1))}
      <p class="muted numbers">{t('guided.move_of', { move: guided.index - lesson.new_from, total: total - lesson.new_from })}</p>
      {#if played}<h2><MoveText move={played} /></h2>{/if}
      <p class="say"><SquareText text={inLanguage(shown.say)} /></p>
      {#if taskIndex !== null}{@render task(taskIndex)}{/if}
      {#if shown.view.comment}
        {#if expanded}
          <div class="longer"><CoachComment comment={shown.view.comment} onmention={(path) => void guided.showMention(shown.view, path)} /></div>
        {:else}
          <button class="more" onclick={() => (expanded = true)}>{t('coach.more')}</button>
        {/if}
      {/if}
    {:else if guided.phase === 'wrong' && attempt}
      <h2><MoveText move={attempt.played} /></h2>
      {#if attempt.kind === 'checking'}
        {#if guided.thinking}<p class="muted">{t('coach.thinking')}</p>{/if}
      {:else}
        {#if attempt.kind === 'bad' && verdict && !attempt.mistake}<div><VerdictTag {verdict} /></div>{/if}
        {#if attempt.mistake}
          <p><SquareText text={inLanguage(attempt.mistake.text)} /></p>
        {:else if attempt.kind === 'other'}
          <p>{t('guided.good_other')}</p>
        {:else if attempt.kind === 'unknown'}
          <p>{t('guided.other')}</p>
        {:else if safeComment}
          <CoachComment comment={safeComment} onmention={(path) => void guided.showMention(attempt.view, path)} />
        {:else}
          <p>{t('coach.bad')}</p>
          {#if attempt.judgement?.reply}<p>{t('coach.reply')} {describeMove(attempt.judgement.reply)}</p>{/if}
        {/if}
        <button class="button primary main" onclick={() => guided.tryAgain()}>{t('coach.try_again')}</button>
      {/if}
    {:else if guided.part === 'review'}
      <p class="muted">{t('guided.review_of', { number: guided.warmUp + 1, total: guided.warmUps.length })}</p>
      {#if guided.phase === 'mine'}
        {#if lastMove}<OpponentMove label={t(`guided.they_played_${theirColor}`)} move={lastMove} />{/if}
        <h2>{t('guided.review_ask')}</h2>
        {@render hints(t('guided.need_help'))}
      {:else}
        <p class="right">{t('coach.right')}</p>
      {/if}
      <button class="more" onclick={() => guided.goTo('goal')}>{t('guided.review_skip')}</button>
    {:else if guided.part === 'surprise' && guided.currentSurprise}
      <p class="muted">{t('guided.surprise_of', { number: guided.surprise + 1, total: lesson.surprises.length })}</p>
      {#if guided.phase === 'theirs'}
        <p class="muted">{t('guided.wait_surprise')}</p>
      {:else if guided.phase === 'mine'}
        <h2>{inLanguage(guided.currentSurprise.question)}</h2>
        <p>{t('guided.answer_moving')}</p>
        {@render hints(t('guided.need_help'))}
      {:else}
        <p class="right">{t('coach.right')}</p>
        <p class="say"><SquareText text={inLanguage(guided.currentSurprise.result)} /></p>
        <div class="buttons">
          {#if guided.hasMoreSurprises}
            <button class="button primary main" onclick={() => guided.nextSurprise()}>{t('guided.one_more')}</button>
          {/if}
          <button class={['button main', { primary: !guided.hasMoreSurprises }]} onclick={() => guided.goTo('play')}>
            {t(guided.hasMoreSurprises ? 'guided.skip' : 'guided.go_play')}
          </button>
        </div>
      {/if}
    {:else if guided.part === 'play'}
      <h2>{t('guided.ready')}</h2>
      <p>{t('guided.ready_text')}</p>
      <div class="stack">
        <button class="button primary" onclick={keepPlaying}>{t('play.continue')}</button>
        <button class="button" onclick={practice}>{t('guided.trainer')}</button>
        {#if coach.nextChapter?.guided}
          <button class="button" onclick={() => void coach.open(coach.lesson!.opening, coach.nextChapter!.id)}>{t('guided.next_lesson')}</button>
        {/if}
      </div>
    {:else if guided.phase === 'why' || guided.phase === 'because'}
      {const answered = $derived(guided.phase === 'because')}
      <p class="muted">{t('guided.why_intro')}</p>
      <h2>{inLanguage(lesson.why.question)}</h2>
      <div class="stack">
        {#each lesson.why.options as option, index (option.text.en)}
          {const rejected = $derived(guided.rejected.includes(index))}
          {const correct = $derived(answered && !option.reply)}
          <button class={['button choice', { correct }]} disabled={rejected || answered} onclick={() => guided.answerWhy(index)}>
            {inLanguage(option.text)}
          </button>
          {#if correct}
            <p class="hint"><span class="right">{t('coach.right')}</span> <SquareText text={inLanguage(lesson.why.right)} /></p>
          {/if}
          {#if rejected && option.reply}<p class="reply"><SquareText text={inLanguage(option.reply)} /></p>{/if}
        {/each}
      </div>
      {#if answered}<button class="button primary main" onclick={() => guided.resume()}>{t('guided.continue')}</button>{/if}
    {:else if guided.phase === 'done'}
      {#if guided.part === 'help'}
        <h2>{t('guided.help_done')}</h2>
        {#if shouldRepeat}<p>{t('guided.help_repeat')}</p>{/if}
        {@render nextPart('alone', t('guided.next_alone'))}
        <button class="more" onclick={() => guided.goTo('help')}>{t('guided.repeat_help')}</button>
      {:else}
        <h2>{t('guided.alone_done')}</h2>
        {#if guided.missed.length === 0}
          <p>{t('guided.alone_clean')}</p>
        {:else if guided.toReview > 0}
          <p>{t(guided.toReview === 1 ? 'guided.alone_missed_one' : 'guided.alone_missed', { count: guided.toReview })}</p>
        {/if}
        {@render nextPart('surprise', t('guided.next_surprise', { count: lesson.surprises.length }))}
        <button class="more" onclick={() => guided.goTo('alone')}>{t('guided.repeat_alone')}</button>
      {/if}
    {:else}
      {#if guided.right}
        {const learned = $derived(guided.learned === null ? null : lesson.moves[guided.learned])}
        <p>
          <span class="right">{t('coach.right')}</span>
          {#if learned}<SquareText text={inLanguage(learned.say)} />{/if}
        </p>
      {/if}
      {#if guided.phase === 'theirs'}
        <p class="muted">{t('trainer.waiting')}</p>
      {:else}
        {#if guided.retrying !== null}<p>{t('guided.retry', { move: guided.retrying + 1, total: guided.missed.length })}</p>{/if}
        {#if lastMove}<OpponentMove label={t(`guided.they_played_${theirColor}`)} move={lastMove} />{/if}
        {#if guided.part === 'help' && !lesson.watch && guided.index > lesson.new_from && guided.shown}
          <p><SquareText text={inLanguage(guided.shown.say)} /></p>
        {/if}
        <h2>{t('trainer.your_turn')}</h2>
        {#if taskIndex !== null}{@render task(taskIndex)}{/if}
        {@render hints(t(guided.part === 'help' ? 'guided.hint' : 'guided.need_help'))}
      {/if}
    {/if}
  </div>

  {#if guided.part === 'watch' && !guided.peek}
    <!-- Fora da área que rola: o botão fica sempre no mesmo lugar. -->
    <div class="steps">
      <button class="button" disabled={guided.index <= guided.watchFrom} onclick={() => guided.watchPrevious()}>{t('coach.previous')}</button>
      {#if guided.index < total}
        <button class="button primary" onclick={() => guided.watchNext()}>{t('coach.next')}</button>
      {:else}
        <button class="button primary" onclick={() => guided.goTo('help')}>{t('guided.go_help')}</button>
      {/if}
    </div>
  {/if}
  <p class="note">{t('openings.ai_note')}</p>
</aside>

<style>
  aside {
    display: flex;
    flex-direction: column;
    gap: 14px;
    min-height: 0;
    padding: 14px;
    border-radius: 12px;
    background: var(--panel);
  }

  nav {
    display: grid;
    gap: 2px;
    font-size: 13px;
  }

  .bars {
    display: grid;
    grid-auto-columns: 1fr;
    grid-auto-flow: column;
    gap: 5px;
  }

  /* A barra é fina, mas a área de clique não. */
  .bars button {
    height: 22px;
    padding: 8px 0;
  }

  .bars button::before {
    content: '';
    display: block;
    height: 6px;
    border-radius: 3px;
    background: var(--panel-hover);
  }

  .bars button:hover::before {
    background: var(--text-muted);
  }

  .bars .before::before {
    background: var(--accent-shadow);
  }

  .bars .current::before {
    background: var(--accent);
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
    line-height: 1.35;
  }

  ol {
    display: grid;
    gap: 8px;
    margin: 0;
    padding-left: 22px;
  }

  .say {
    font-size: 17px;
  }

  .task {
    justify-self: start;
    padding: 4px 10px;
    border-radius: var(--radius);
    background: var(--panel-raised);
    font-size: 14px;
  }

  .task span {
    color: var(--text-muted);
  }

  .right {
    color: var(--accent);
    font-weight: 700;
  }

  .next {
    display: grid;
    gap: 4px;
    padding: 12px 14px 14px;
    border-radius: var(--radius);
    background: var(--panel-raised);
  }

  .next .muted {
    font-size: 13px;
  }

  h3 {
    font-size: 17px;
    line-height: 1.35;
  }

  .next .button {
    margin-top: 8px;
  }

  .hint,
  .reply {
    padding-left: 12px;
    border-left: 3px solid var(--accent-shadow);
  }

  .reply {
    border-color: var(--caution);
    font-size: 15px;
  }

  .longer {
    display: grid;
    gap: 12px;
    padding-top: 12px;
    border-top: 1px solid var(--border);
  }

  .more {
    justify-self: start;
    padding: 4px 0;
    color: var(--accent);
    font-weight: 600;
  }

  .more:hover {
    color: var(--accent-hover);
    text-decoration: underline;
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

  .stack {
    display: grid;
    gap: 8px;
    font-size: 15px;
  }

  .choice {
    font-weight: 400;
    line-height: 1.4;
    text-align: left;
  }

  /* Desativado, mas sem apagar: é a resposta que a pessoa precisa ler. */
  .choice.correct {
    box-shadow: inset 0 0 0 2px var(--accent);
    opacity: 1;
  }

  .steps {
    display: grid;
    grid-template-columns: 1fr 2fr;
    gap: 10px;
  }

  .note {
    color: var(--text-muted);
    font-size: 12px;
    text-align: center;
  }
</style>
