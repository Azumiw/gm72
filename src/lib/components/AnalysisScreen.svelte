<script lang="ts">
  import type { DrawShape } from '@lichess-org/chessground/draw';
  import type { Key } from '@lichess-org/chessground/types';
  import type { Color } from '../api';
  import { classIconSvg } from '../classIcons';
  import { t } from '../i18n/index.svelte';
  import { analysis } from '../stores/analysis.svelte';
  import AnalysisPanel from './AnalysisPanel.svelte';
  import Board from './Board.svelte';
  import BoardLayout from './BoardLayout.svelte';
  import EvalBar from './EvalBar.svelte';
  import FlipButton from './FlipButton.svelte';

  const topColor = $derived<Color>(analysis.flipped ? 'white' : 'black');
  const bottomColor = $derived<Color>(analysis.flipped ? 'black' : 'white');

  const SHORTCUTS: Record<string, () => void> = {
    ArrowLeft: () => analysis.previous(),
    ArrowRight: () => analysis.next(),
    Home: () => analysis.first(),
    End: () => analysis.last(),
    Escape: () => (analysis.promotion ? analysis.cancelPromotion() : analysis.backToGame()),
  };

  function handleKey(event: KeyboardEvent) {
    // Com um campo em uso, as teclas são dele.
    const typing = event.target instanceof HTMLElement && event.target.closest('input, select, textarea');
    const shortcut = SHORTCUTS[event.key];
    if (typing || !shortcut || event.ctrlKey || event.altKey || event.metaKey) return;
    event.preventDefault();
    shortcut();
  }

  /** Seta do melhor lance (ou do que está sob o mouse no painel) e ícone da classificação do lance jogado. */
  const shapes = $derived.by(() => {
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
  });
</script>

<svelte:window onkeydown={handleKey} />

{#snippet player(color: Color)}
  <span class="swatch {color}"></span>
  <span class="name">{analysis.game?.tags[color] || t(`common.${color}`)}</span>
  {#if analysis.game?.tags[`${color}_elo`]}<span class="muted numbers">({analysis.game.tags[`${color}_elo`]})</span>{/if}
{/snippet}

<BoardLayout>
  {#snippet top()}{@render player(topColor)}{/snippet}
  {#snippet bottom()}
    {@render player(bottomColor)}
    <FlipButton onflip={() => (analysis.flipped = !analysis.flipped)} />
  {/snippet}
  {#snippet bar()}
    <EvalBar
      evaluation={analysis.position?.evaluation ?? null}
      flipped={analysis.flipped}
      keepLast={analysis.testLine !== null}
    />
  {/snippet}
  {#snippet board()}
    <Board
      position={analysis.position}
      lastMove={analysis.lastMove}
      flipped={analysis.flipped}
      canMove={!analysis.isAnalyzing}
      {shapes}
      revision={analysis.boardRevision}
      promoting={analysis.promotion !== null}
      onmove={(from, to) => void analysis.movePiece(from, to)}
      onpromote={(piece) => {
        const pending = analysis.promotion;
        if (pending) void analysis.movePiece(pending.from, pending.to, piece);
      }}
      oncancelpromotion={() => analysis.cancelPromotion()}
    />
  {/snippet}
  {#snippet panel()}<AnalysisPanel />{/snippet}
</BoardLayout>

<style>
  .name {
    overflow: hidden;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .swatch {
    flex: none;
    width: 14px;
    height: 14px;
    border: 1px solid var(--eval-middle);
    border-radius: 3px;
    background: var(--eval-black);
  }

  .swatch.white {
    background: var(--eval-white);
  }
</style>
