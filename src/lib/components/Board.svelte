<script lang="ts">
  import { Chessground } from '@lichess-org/chessground';
  import type { Api } from '@lichess-org/chessground/api';
  import type { DrawShape } from '@lichess-org/chessground/draw';
  import type { Key } from '@lichess-org/chessground/types';
  import { onMount } from 'svelte';
  import type { Position } from '../api';
  import { bendKnightArrows } from '../knightArrow';
  import { play, soundBetween } from '../sounds';
  import PromotionPicker from './PromotionPicker.svelte';

  interface Props {
    position: Position | null;
    lastMove: { from: string; to: string } | null;
    flipped: boolean;
    canMove: boolean;
    /** Setas e ícones desenhados sobre as casas. */
    shapes: DrawShape[];
    /** Muda quando o tabuleiro precisa desfazer um movimento recusado. */
    revision: number;
    /** Um peão chegou ao fim e espera a escolha da peça. */
    promoting: boolean;
    onmove: (from: string, to: string) => void;
    onpromote: (piece: string) => void;
    oncancelpromotion: () => void;
  }
  let { position, lastMove, flipped, canMove, shapes, revision, promoting, onmove, onpromote, oncancelpromotion }: Props =
    $props();

  let element: HTMLElement;
  let ground = $state.raw<Api>();

  onMount(() => {
    const stopBending = bendKnightArrows(element);
    ground = Chessground(element, {
      animation: { duration: 180 },
      highlight: { lastMove: true, check: true },
      premovable: { enabled: false },
      // Desenhar com o botão direito serve para estudar a posição.
      drawable: {
        enabled: true,
        brushes: {
          green: { key: 'green', color: '#15781b', opacity: 1, lineWidth: 10 },
          red: { key: 'red', color: '#882020', opacity: 1, lineWidth: 10 },
          blue: { key: 'blue', color: '#003088', opacity: 1, lineWidth: 10 },
          yellow: { key: 'yellow', color: '#e68f00', opacity: 1, lineWidth: 10 },
          best: { key: 'best', color: 'var(--board-arrow)', opacity: 1, lineWidth: 11 },
        },
      },
      movable: {
        free: false,
        events: { after: (from, to) => onmove(from, to) },
      },
    });
    return () => {
      stopBending();
      ground?.destroy();
    };
  });

  $effect(() => {
    // Lido para o efeito rodar de novo quando um movimento precisa ser desfeito.
    void revision;
    if (!ground || !position) return;
    ground.set({
      fen: position.fen,
      orientation: flipped ? 'black' : 'white',
      turnColor: position.turn,
      check: position.check,
      lastMove: lastMove ? [lastMove.from as Key, lastMove.to as Key] : [],
      movable: {
        color: canMove ? position.turn : undefined,
        dests: new Map(Object.entries(position.destinations)) as Map<Key, Key[]>,
      },
    });
  });

  // Não é estado: só guarda de onde a posição veio. A primeira aparece em silêncio.
  let heard: string | null = null;
  $effect(() => {
    if (!position) return;
    const sound = heard && soundBetween(heard, position.fen);
    heard = position.fen;
    if (sound) play(sound);
  });

  // Separado, para passar o mouse nas sugestões não mexer nas peças.
  $effect(() => ground?.setAutoShapes(shapes));
</script>

<div class="wrapper">
  <div class="board" bind:this={element}></div>
  {#if promoting && position}<PromotionPicker color={position.turn} onchoose={onpromote} oncancel={oncancelpromotion} />{/if}
</div>

<style>
  .wrapper {
    position: relative;
    width: var(--board-size);
    height: var(--board-size);
  }

  .board {
    width: 100%;
    height: 100%;
  }

  .wrapper :global(cg-board) {
    border-radius: 4px;
    background: repeating-conic-gradient(var(--square-dark) 0 25%, var(--square-light) 0 50%) 0 0 / 25% 25%;
  }

  .wrapper :global(square.last-move) {
    background: var(--square-last-move);
  }

  .wrapper :global(square.selected) {
    background: var(--square-selected);
  }

  .wrapper :global(square.move-dest) {
    background: radial-gradient(rgb(0 0 0 / 22%) 22%, transparent 24%);
  }

  .wrapper :global(square.oc.move-dest) {
    background: radial-gradient(transparent 78%, rgb(0 0 0 / 22%) 80%);
  }

  .wrapper :global(square.move-dest:hover) {
    background: rgb(0 0 0 / 18%);
  }

  .wrapper :global(square.check) {
    background: radial-gradient(rgb(255 0 0 / 90%) 0%, rgb(231 0 0 / 80%) 25%, transparent 88%);
  }

  /* Coordenadas dentro das casas da borda, na cor da casa oposta. */
  .wrapper :global(coords) {
    font: 700 12px 'Segoe UI', sans-serif;
    opacity: 1;
  }

  .wrapper :global(coords.ranks) {
    top: 3px;
    left: 3px;
  }

  .wrapper :global(coords.ranks coord) {
    transform: none;
  }

  .wrapper :global(coords.files) {
    bottom: 1px;
    left: -4px;
    text-align: right;
    text-transform: lowercase;
  }

  /* A letra tem a cor contrária à da casa. Girar o tabuleiro troca as cores
     das casas da borda, então as regras se invertem. */
  .wrapper :global(.orientation-white .ranks coord:nth-child(odd)),
  .wrapper :global(.orientation-white .files coord:nth-child(odd)),
  .wrapper :global(.orientation-black .ranks coord:nth-child(even)),
  .wrapper :global(.orientation-black .files coord:nth-child(even)) {
    color: var(--square-light);
  }

  .wrapper :global(.orientation-white .ranks coord:nth-child(even)),
  .wrapper :global(.orientation-white .files coord:nth-child(even)),
  .wrapper :global(.orientation-black .ranks coord:nth-child(odd)),
  .wrapper :global(.orientation-black .files coord:nth-child(odd)) {
    color: var(--square-dark);
  }
</style>
