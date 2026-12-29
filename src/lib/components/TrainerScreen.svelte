<script lang="ts">
  import type { DrawShape } from '@lichess-org/chessground/draw';
  import type { Key } from '@lichess-org/chessground/types';
  import { inLanguage, t } from '../i18n/index.svelte';
  import { preview } from '../stores/preview.svelte';
  import { trainer } from '../stores/trainer.svelte';
  import BackButton from './BackButton.svelte';
  import Board from './Board.svelte';
  import BoardLayout from './BoardLayout.svelte';
  import EvalBar from './EvalBar.svelte';
  import FlipButton from './FlipButton.svelte';
  import TrainerPanel from './TrainerPanel.svelte';

  function handleKey(event: KeyboardEvent) {
    if (event.key !== 'Escape') return;
    if (trainer.promotion) trainer.cancelPromotion();
    else if (trainer.peek) trainer.backFromPeek();
    else trainer.tryAgain();
  }

  const shapes = $derived.by((): DrawShape[] => {
    if (preview.arrow) return [{ orig: preview.arrow.from as Key, dest: preview.arrow.to as Key, brush: 'best' }];
    if (trainer.phase === 'mine' && !trainer.peek && trainer.taught && trainer.hint > 0) {
      const { from, to } = trainer.taught;
      return [{ orig: from as Key, dest: trainer.hint > 1 ? (to as Key) : undefined, brush: 'best' }];
    }
    // As setas de um acerto poderiam entregar o próximo lance; as do erro explicam.
    if (trainer.phase !== 'wrong' || trainer.peek) return [];
    return (trainer.attempt?.comment?.arrows ?? []).map(([from, to]) => ({ orig: from as Key, dest: to as Key, brush: 'best' }));
  });
</script>

<svelte:window onkeydown={handleKey} />

<BoardLayout>
  {#snippet top()}
    <BackButton label={t('trainer.leave')} onclick={() => trainer.leave()} />
    <strong>{t('openings.trainer')}</strong>
    <span class="score numbers">{t('trainer.hits', { hits: trainer.hits, total: trainer.total })}</span>
  {/snippet}
  {#snippet bottom()}
    <span class="muted">{trainer.view?.name ? inLanguage(trainer.view.name) : ''}</span>
    <FlipButton onflip={() => (trainer.flipped = !trainer.flipped)} />
  {/snippet}
  {#snippet bar()}
    <EvalBar evaluation={trainer.view?.position.evaluation ?? null} flipped={trainer.flipped} keepLast />
  {/snippet}
  {#snippet board()}
    <Board
      position={trainer.view?.position ?? null}
      lastMove={trainer.view?.moves.at(-1) ?? null}
      flipped={trainer.flipped}
      canMove={trainer.canMove}
      {shapes}
      revision={trainer.boardRevision}
      promoting={trainer.promotion !== null}
      onmove={(from, to) => void trainer.movePiece(from, to)}
      onpromote={(piece) => {
        const pending = trainer.promotion;
        if (pending) void trainer.movePiece(pending.from, pending.to, piece);
      }}
      oncancelpromotion={() => trainer.cancelPromotion()}
    />
  {/snippet}
  {#snippet panel()}<TrainerPanel />{/snippet}
</BoardLayout>

<style>
  .score {
    margin-left: auto;
    color: var(--text-muted);
    font-size: 13px;
  }
</style>
