<script lang="ts">
  import type { Move, Verdict } from '../api';
  import { t } from '../i18n/index.svelte';
  import { describeMove } from '../moveText';
  import { preview } from '../stores/preview.svelte';
  import ClassIcon from './ClassIcon.svelte';
  import PieceIcon from './PieceIcon.svelte';

  interface Props {
    move: Move;
    onclick: () => void;
    /** Marca o lance quando ele é um erro ou o que se treina. */
    verdict?: Verdict;
    current?: boolean;
    /** Dentro de uma frase o botão não pode aumentar a altura da linha. */
    inline?: boolean;
    /** Sem fundo, para uma sequência longa de lances. */
    plain?: boolean;
  }
  let { move, onclick, verdict, current = false, inline = false, plain = false }: Props = $props();

  // Desenho da peça e casa de destino: dá para entender sem conhecer as siglas.
  const target = $derived(move.castling ? t(`say.castling_${move.castling}`) : (move.captured ? '×' : '') + move.to);
  const icon = $derived(
    verdict === 'taught' ? 'best' : verdict === 'trap' ? 'blunder' : verdict === 'good' ? undefined : verdict,
  );
  const words = $derived(describeMove(move) + (verdict && icon ? `. ${t(`verdict.${verdict}`)}` : ''));
</script>

<button
  class={{ inline, plain, current }}
  aria-current={current ? 'step' : undefined}
  aria-label={words}
  title={words}
  {onclick}
  onmouseenter={() => (preview.arrow = { from: move.from, to: move.to })}
  onmouseleave={() => (preview.arrow = null)}
>
  <PieceIcon piece={move.piece} color={move.black ? 'black' : 'white'} />
  <span>{target}</span>
  {#if icon}<ClassIcon moveClass={icon} />{/if}
</button>

<style>
  button {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 4px 8px 4px 4px;
    border-radius: 6px;
    background: var(--panel-raised);
    font-weight: 600;
    white-space: nowrap;
  }

  button.plain {
    gap: 3px;
    padding: 2px 5px 2px 2px;
    background: none;
  }

  button:hover {
    background: var(--panel-hover);
  }

  button.current {
    background: var(--panel-hover);
    box-shadow: inset 0 -2px 0 var(--accent);
  }

  button.inline {
    gap: 3px;
    margin: -3px 0;
    padding: 1px 5px 1px 1px;
    vertical-align: middle;
    line-height: 1.3;
  }
</style>
