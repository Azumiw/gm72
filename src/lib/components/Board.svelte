<script lang="ts">
  import { Chessground } from '@lichess-org/chessground';
  import type { Api } from '@lichess-org/chessground/api';
  import type { DrawShape } from '@lichess-org/chessground/draw';
  import type { Key } from '@lichess-org/chessground/types';
  import { onMount } from 'svelte';
  import { classIconSvg } from '../classIcons';
  import { bendKnightArrows } from '../knightArrow';
  import { analysis } from '../stores/analysis.svelte';
  import PromotionPicker from './PromotionPicker.svelte';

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
        events: { after: (from, to) => void analysis.movePiece(from, to) },
      },
    });
    return () => {
      stopBending();
      ground?.destroy();
    };
  });

  /** Seta do melhor lance (ou do que está sob o mouse no painel) e ícone da classificação do lance jogado. */
  function shapes(): DrawShape[] {
    const result: DrawShape[] = [];
    const preview = analysis.preview?.position === analysis.position ? analysis.preview?.move : undefined;
    const arrow = preview ?? analysis.position?.evaluation?.lines[0]?.moves[0];
    if (arrow) result.push({ orig: arrow.from as Key, dest: arrow.to as Key, brush: 'best' });

    const played = analysis.testLine ? null : analysis.game?.moves[analysis.ply - 1];
    if (played?.class) {
      // Na coluna e na linha da borda o ícone entra um pouco, para não ser cortado.
      const lastFile = analysis.flipped ? 'a' : 'h';
      const topRank = analysis.flipped ? '1' : '8';
      const x = played.to[0] === lastFile ? 58 : 72;
      const y = played.to[1] === topRank ? 2 : -14;
      result.push({
        orig: played.to as Key,
        customSvg: { html: `<g transform="translate(${x} ${y}) scale(.42)">${classIconSvg(played.class)}</g>` },
      });
    }
    return result;
  }

  $effect(() => {
    const position = analysis.position;
    // Lido para o efeito rodar de novo quando um movimento precisa ser desfeito.
    void analysis.boardRevision;
    if (!ground || !position) return;
    const lastMove = analysis.lastMove;
    ground.set({
      fen: position.fen,
      orientation: analysis.flipped ? 'black' : 'white',
      turnColor: position.turn,
      check: position.check,
      lastMove: lastMove ? [lastMove.from as Key, lastMove.to as Key] : [],
      movable: {
        color: analysis.isAnalyzing ? undefined : position.turn,
        dests: new Map(Object.entries(position.destinations)) as Map<Key, Key[]>,
      },
    });
  });

  // Separado, para passar o mouse nas sugestões não mexer nas peças.
  $effect(() => ground?.setAutoShapes(shapes()));
</script>

<div class="wrapper">
  <div class="board" bind:this={element}></div>
  {#if analysis.promotion}<PromotionPicker />{/if}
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

  .wrapper :global(.orientation-white .ranks coord:nth-child(odd)),
  .wrapper :global(.orientation-white .files coord:nth-child(odd)),
  .wrapper :global(.orientation-black .ranks coord:nth-child(odd)),
  .wrapper :global(.orientation-black .files coord:nth-child(odd)) {
    color: var(--square-light);
  }

  .wrapper :global(.orientation-white .ranks coord:nth-child(even)),
  .wrapper :global(.orientation-white .files coord:nth-child(even)),
  .wrapper :global(.orientation-black .ranks coord:nth-child(even)),
  .wrapper :global(.orientation-black .files coord:nth-child(even)) {
    color: var(--square-dark);
  }
</style>
