<script lang="ts">
  import { t } from '../i18n/index.svelte';
  import { analysis } from '../stores/analysis.svelte';
  import { app } from '../stores/app.svelte';
  import { play } from '../stores/play.svelte';
  import { preview } from '../stores/preview.svelte';
  import BackButton from './BackButton.svelte';
  import Board from './Board.svelte';
  import BoardLayout from './BoardLayout.svelte';
  import CapturedPieces from './CapturedPieces.svelte';
  import FlipButton from './FlipButton.svelte';
  import PlayPanel from './PlayPanel.svelte';

  let confirming = $state<'resign' | 'leave' | null>(null);
  const underway = $derived(play.phase === 'mine' || play.phase === 'theirs');

  $effect(() => {
    // O Stockfish ficou livre: a partida continua sozinha. Um erro espera a pessoa.
    if (play.waiting && !play.error && !analysis.isAnalyzing) void play.resume();
  });

  function leave() {
    // Sair apaga a partida, e um clique sem querer não deveria bastar.
    if (underway) confirming = 'leave';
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
    else if (confirming) confirming = null;
    else if (play.peek) play.backFromPeek();
  }
</script>

<svelte:window onkeydown={handleKey} />

<!-- Sem barra de avaliação: ela diria na hora se o lance foi bom, e isto é um jogo. -->
<BoardLayout>
  {#snippet top()}
    <BackButton label={t('play.leave')} onclick={leave} />
    <strong>Stockfish</strong>
    {#if play.phase !== 'setup'}<span class="muted">{t(`play.${play.strength}`)}</span>{/if}
    {#if play.view}<CapturedPieces by={theirs} material={play.view.material} />{/if}
  {/snippet}
  {#snippet bottom()}
    <strong>{t('play.you')}</strong>
    {#if play.view}<CapturedPieces by={play.side} material={play.view.material} />{/if}
    <FlipButton onflip={() => (play.flipped = !play.flipped)} />
  {/snippet}
  {#snippet board()}
    <Board
      position={play.view?.position ?? null}
      lastMove={play.view?.moves.at(-1) ?? null}
      flipped={play.flipped}
      canMove={play.canMove}
      owner={underway && !play.peek ? play.side : null}
      premove={app.settings?.settings.premove}
      shapes={preview.shapes ?? []}
      revision={play.boardRevision}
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
