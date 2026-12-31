<script lang="ts">
  import { untrack } from 'svelte';
  import { t } from '../i18n/index.svelte';
  import { app } from '../stores/app.svelte';
  import { play } from '../stores/play.svelte';
  import { preview } from '../stores/preview.svelte';
  import BackButton from './BackButton.svelte';
  import Board from './Board.svelte';
  import BoardLayout from './BoardLayout.svelte';
  import CapturedPieces from './CapturedPieces.svelte';
  import ClockFace from './ClockFace.svelte';
  import FlipButton from './FlipButton.svelte';
  import PlayPanel from './PlayPanel.svelte';

  let confirming = $state<'resign' | 'leave' | null>(null);

  $effect(() => {
    // Sem partida, a aba oferece uma nova.
    if (!play.start) untrack(() => void play.prepareNew());
  });

  function leave() {
    // Sair apaga a partida, e um clique sem querer não deveria bastar.
    if (play.underway) confirming = 'leave';
    else play.leave();
  }

  const theirs = $derived(play.side === 'white' ? 'black' : 'white');

  const STEPS: Record<string, () => void> = {
    ArrowLeft: () => play.step(-1),
    ArrowRight: () => play.step(1),
    Home: () => void play.look(0),
    End: () => play.backFromPeek(),
  };

  function handleKey(event: KeyboardEvent) {
    const step = STEPS[event.key];
    if (step && play.phase !== 'setup' && !event.ctrlKey && !event.altKey && !event.metaKey) {
      event.preventDefault();
      step();
      return;
    }
    if (event.key !== 'Escape') return;
    if (play.promotion) play.cancelPromotion();
    else if (play.pending) play.pending = null;
    else if (confirming) confirming = null;
    else if (play.peek) play.backFromPeek();
  }
</script>

<svelte:window onkeydown={handleKey} />

<!-- Sem barra de avaliação: ela diria na hora se o lance foi bom, e isto é um jogo. -->
<BoardLayout>
  {#snippet top()}
    {#if play.fromLesson || play.phase !== 'setup'}
      <BackButton label={t(play.underway ? 'play.leave' : 'play.back')} compact={play.clock !== null} onclick={leave} />
    {/if}
    <strong>Stockfish</strong>
    {#if play.phase !== 'setup'}<span class={['muted', { level: play.clock }]}>{t(`play.${play.strength}`)}</span>{/if}
    {#if play.view}<CapturedPieces by={theirs} material={play.view.material} />{/if}
    {#if play.clock}<span class="end"><ClockFace side={theirs} turn={play.phase === 'theirs'} /></span>{/if}
  {/snippet}
  {#snippet bottom()}
    <strong>{t('play.you')}</strong>
    {#if play.view}<CapturedPieces by={play.side} material={play.view.material} />{/if}
    {#if play.clock}<span class="end"><ClockFace side={play.side} turn={play.phase === 'mine'} /></span>{/if}
    <FlipButton onflip={() => (play.flipped = !play.flipped)} />
  {/snippet}
  {#snippet board()}
    <Board
      position={play.view?.position ?? null}
      lastMove={play.view?.moves.at(-1) ?? null}
      flipped={play.flipped}
      canMove={play.canMove}
      owner={play.underway && !play.peek ? play.side : null}
      premove={app.settings?.settings.premove}
      shapes={preview.shapes ?? []}
      revision={play.boardRevision}
      game={play.game}
      promoting={play.promotion !== null}
      onmove={(from, to, premoved) => void play.movePiece(from, to, null, premoved)}
      onpromote={(piece) => {
        const pending = play.promotion;
        if (pending) void play.movePiece(pending.from, pending.to, piece);
      }}
      oncancelpromotion={() => play.cancelPromotion()}
    />
  {/snippet}
  {#snippet panel()}<PlayPanel bind:confirming />{/snippet}
</BoardLayout>

<style>
  .end {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-left: auto;
  }

  /* Com relógio, muitas capturas e uma janela pequena, a faixa não comporta tudo. */
  @container (width < 610px) or (height < 680px) {
    .level {
      display: none;
    }
  }

  /* O botão de girar já se empurra para a direita. */
  .end + :global(button) {
    margin-left: 0;
  }
</style>
