<script lang="ts">
  import type { Move } from '../api';
  import { formatSan, t } from '../i18n/index.svelte';
  import { describeMove } from '../moveText';
  import { trainer, type ReviewEntry } from '../stores/trainer.svelte';
  import CoachComment from './CoachComment.svelte';
  import MoveChip from './MoveChip.svelte';
  import VerdictTag from './VerdictTag.svelte';

  let { entries }: { entries: ReviewEntry[] } = $props();

  /** Do mais importante para o menos. */
  const GROUPS = ['bad', 'inaccuracy', 'good', 'hint'] as const;
  const groups = $derived(
    GROUPS.map((kind) => ({ kind, found: entries.filter((entry) => entry.kind === kind) })).filter(({ found }) => found.length > 0),
  );
  let opened = $state.raw<ReviewEntry | null>(null);

  /** Num pedido de ajuda não houve lance: mostra o que a dica apontava. */
  const moveOf = (entry: ReviewEntry) => (entry.kind === 'hint' ? entry.better : entry.view.moves.at(-1));

  function toggle(entry: ReviewEntry) {
    opened = opened === entry ? null : entry;
    if (opened) trainer.showReview(entry);
    else trainer.backFromPeek();
  }
</script>

<p class="muted">{t('trainer.review_tip')}</p>
{#snippet title(move: Move, entry: ReviewEntry)}
  <button class="move" aria-expanded={opened === entry} onclick={() => toggle(entry)}>
    <span>
      {move.number}{move.black ? '…' : '.'}
      <strong>{describeMove(move)}</strong>
      <span class="muted san">{formatSan(move.san)}</span>
    </span>
    {#if entry.verdict && entry.kind === 'bad'}<VerdictTag verdict={entry.verdict} />{/if}
  </button>
{/snippet}

{#each groups as { kind, found } (kind)}
  <section>
    <h3>{t(`trainer.review_${kind}`)}</h3>
    <ul>
      {#each found as entry (entry)}
        <li>
          {@render title(moveOf(entry)!, entry)}
          {#if entry.better && entry.kind !== 'hint'}
            <p>
              {t(entry.fromLesson ? 'trainer.lesson_move' : 'trainer.better')}
              {describeMove(entry.better)}
              <MoveChip inline move={entry.better} onclick={() => void trainer.showMention(entry.view, [entry.better!.uci])} />
            </p>
          {/if}
          {#if opened === entry && entry.view.comment && entry.kind !== 'hint'}
            <CoachComment comment={entry.view.comment} onmention={(path) => void trainer.showMention(entry.view, path)} />
          {/if}
        </li>
      {/each}
    </ul>
  </section>
{/each}

<style>
  section {
    display: grid;
    gap: 6px;
  }

  h3 {
    font-size: 15px;
  }

  ul {
    display: grid;
    gap: 8px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    gap: 6px;
    padding: 8px 12px;
    border-radius: var(--radius);
    background: var(--panel-raised);
  }

  p {
    font-size: 15px;
    line-height: 1.5;
  }

  .move {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 4px 8px;
    padding: 0;
    text-align: left;
    user-select: none;
  }

  .move:hover strong {
    text-decoration: underline;
  }

  .san {
    font-size: 14px;
  }
</style>
