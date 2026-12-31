<script lang="ts">
  import type { DrawShape } from '@lichess-org/chessground/draw';
  import type { Key } from '@lichess-org/chessground/types';
  import { inLanguage, t } from '../i18n/index.svelte';
  import { coach } from '../stores/coach.svelte';
  import { guided, HINT_MOVE, HINT_PIECE } from '../stores/guided.svelte';
  import { preview } from '../stores/preview.svelte';
  import BackButton from './BackButton.svelte';
  import Board from './Board.svelte';
  import BoardLayout from './BoardLayout.svelte';
  import EvalBar from './EvalBar.svelte';
  import FlipButton from './FlipButton.svelte';
  import GuidedPanel from './GuidedPanel.svelte';

  function handleKey(event: KeyboardEvent) {
    if (event.ctrlKey || event.altKey || event.metaKey) return;
    if (event.key === 'Escape') {
      if (guided.promotion) guided.cancelPromotion();
      else if (guided.peek) guided.backFromPeek();
      else guided.tryAgain();
    } else if (guided.part === 'watch' && event.key === 'ArrowRight') guided.watchNext();
    else if (guided.part === 'watch' && event.key === 'ArrowLeft') guided.watchPrevious();
    else return;
    event.preventDefault();
  }

  const draw = (marks: { arrows: [string, string][]; squares: string[] }): DrawShape[] => [
    ...marks.arrows.map(([from, to]) => ({ orig: from as Key, dest: to as Key, brush: 'best' })),
    ...marks.squares.map((square) => ({ orig: square as Key, brush: 'best' })),
  ];

  const shapes = $derived.by((): DrawShape[] => {
    if (preview.shapes) return preview.shapes;
    if (guided.peek) return guided.peek.comment ? draw(guided.peek.comment) : [];
    if (guided.attempt) return guided.attempt.mistake ? draw(guided.attempt.mistake) : [];
    if (guided.part === 'watch') return guided.shown?.view.comment ? draw(guided.shown.view.comment) : [];
    // Jogando, só a ajuda pedida aparece: as setas do comentário entregariam o próximo lance.
    if (guided.phase !== 'mine' || !guided.expected || guided.hint < HINT_PIECE) return [];
    const { from, to } = guided.expected;
    return [{ orig: from as Key, dest: guided.hint === HINT_MOVE ? (to as Key) : undefined, brush: 'best' }];
  });
</script>

<svelte:window onkeydown={handleKey} />

<BoardLayout>
  {#snippet top()}
    <BackButton label={t('coach.chapters')} onclick={() => coach.close()} />
    <span class="name">{guided.lesson ? inLanguage(guided.lesson.name) : ''}</span>
  {/snippet}
  {#snippet bottom()}
    <span class="name muted">{guided.view?.name ? inLanguage(guided.view.name) : ''}</span>
    <FlipButton onflip={() => (guided.flipped = !guided.flipped)} />
  {/snippet}
  {#snippet bar()}
    <EvalBar evaluation={guided.view?.position.evaluation ?? null} flipped={guided.flipped} keepLast={guided.attempt !== null || guided.peek !== null} />
  {/snippet}
  {#snippet board()}
    <Board
      position={guided.view?.position ?? null}
      lastMove={guided.view?.moves.at(-1) ?? null}
      flipped={guided.flipped}
      canMove={guided.canMove}
      {shapes}
      revision={guided.boardRevision}
      promoting={guided.promotion !== null}
      onmove={(from, to) => void guided.movePiece(from, to)}
      onpromote={(piece) => {
        const pending = guided.promotion;
        if (pending) void guided.movePiece(pending.from, pending.to, piece);
      }}
      oncancelpromotion={() => guided.cancelPromotion()}
    />
  {/snippet}
  {#snippet panel()}<GuidedPanel />{/snippet}
</BoardLayout>

<style>
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 600;
  }

  .name.muted {
    font-weight: 400;
  }
</style>
