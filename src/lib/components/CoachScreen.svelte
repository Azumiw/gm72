<script lang="ts">
  import type { DrawShape } from '@lichess-org/chessground/draw';
  import type { Key } from '@lichess-org/chessground/types';
  import { inLanguage, t } from '../i18n/index.svelte';
  import { coach } from '../stores/coach.svelte';
  import Board from './Board.svelte';
  import BoardLayout from './BoardLayout.svelte';
  import CoachPanel from './CoachPanel.svelte';
  import EvalBar from './EvalBar.svelte';
  import FlipButton from './FlipButton.svelte';

  const total = $derived(coach.lesson?.steps.length ?? 1);

  const SHORTCUTS: Record<string, () => void> = {
    ArrowLeft: () => coach.previous(),
    ArrowRight: () => coach.next(),
    Home: () => coach.goTo(0),
    End: () => coach.goTo(total - 1),
    Escape: () => (coach.promotion ? coach.cancelPromotion() : coach.isAside && coach.toMainLine()),
  };

  function handleKey(event: KeyboardEvent) {
    const shortcut = SHORTCUTS[event.key];
    if (!shortcut || event.ctrlKey || event.altKey || event.metaKey) return;
    event.preventDefault();
    shortcut();
  }

  /** As setas e casas do comentário ou, com o mouse sobre um lance, só a dele. */
  const shapes = $derived.by((): DrawShape[] => {
    if (coach.preview) return [{ orig: coach.preview.from as Key, dest: coach.preview.to as Key, brush: 'best' }];
    const kind = coach.branch ? 'move' : coach.current?.kind;
    const comment = coach.view?.comment;
    // Na pergunta, as setas entregariam a resposta ou falariam do lance anterior.
    if (!comment || kind === 'ask' || kind === 'intro' || kind === 'end') return [];
    return [
      ...comment.arrows.map(([from, to]) => ({ orig: from as Key, dest: to as Key, brush: 'best' })),
      ...comment.squares.map((square) => ({ orig: square as Key, brush: 'best' })),
    ];
  });
</script>

<svelte:window onkeydown={handleKey} />

<BoardLayout>
  {#snippet top()}
    <button class="chapters" onclick={() => coach.close()}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 5l-8 7 8 7" /></svg>{t('coach.chapters')}
    </button>
    <span class="name">{coach.lesson ? inLanguage(coach.lesson.name) : ''}</span>
    <span class="step numbers">{t('coach.step', { step: coach.step + 1, total })}</span>
  {/snippet}
  {#snippet bottom()}
    <span class="variation muted">{coach.view?.name ? inLanguage(coach.view.name) : ''}</span>
    <FlipButton onflip={() => (coach.flipped = !coach.flipped)} />
  {/snippet}
  {#snippet bar()}
    <EvalBar evaluation={coach.view?.position.evaluation ?? null} flipped={coach.flipped} keepLast={coach.branch !== null} />
  {/snippet}
  {#snippet board()}
    <Board
      position={coach.view?.position ?? null}
      lastMove={coach.view?.moves.at(-1) ?? null}
      flipped={coach.flipped}
      canMove
      {shapes}
      revision={coach.boardRevision}
      promoting={coach.promotion !== null}
      onmove={(from, to) => void coach.movePiece(from, to)}
      onpromote={(piece) => {
        const pending = coach.promotion;
        if (pending) void coach.movePiece(pending.from, pending.to, piece);
      }}
      oncancelpromotion={() => coach.cancelPromotion()}
    />
  {/snippet}
  {#snippet panel()}<CoachPanel />{/snippet}
</BoardLayout>

<style>
  .chapters {
    display: flex;
    flex: none;
    align-items: center;
    gap: 4px;
    margin-left: -6px;
    padding: 4px 8px 4px 4px;
    border-radius: var(--radius);
    color: var(--text-muted);
    font-weight: 600;
  }

  .chapters:hover {
    background: var(--panel-raised);
    color: var(--text);
  }

  svg {
    width: 17px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2.4;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .name,
  .variation {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .name {
    font-weight: 600;
  }

  .step {
    flex: none;
    margin-left: auto;
    color: var(--text-muted);
    font-size: 13px;
  }
</style>
