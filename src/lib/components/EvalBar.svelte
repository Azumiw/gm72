<script lang="ts">
  import type { Evaluation } from '../api';
  import { formatScore, t } from '../i18n/index.svelte';

  interface Props {
    evaluation: Evaluation | null;
    flipped: boolean;
    /** Enquanto a posição nova é avaliada, mantém o último valor em vez de
        pular para o meio e voltar. */
    keepLast: boolean;
  }
  let { evaluation, flipped, keepLast }: Props = $props();

  let shown = $state.raw<Evaluation | null>(null);
  $effect(() => {
    if (evaluation) shown = evaluation;
    else if (!keepLast) shown = null;
  });

  const whitePercent = $derived(shown?.white_win_percent ?? 50);
  const label = $derived(shown ? formatScore(shown.score).replace(/^[+−]/, '') : '');
  const whiteAhead = $derived(whitePercent >= 50);
</script>

<div
  class={['bar numbers', { flipped }]}
  role="img"
  aria-label="{t('eval.bar')}: {shown ? formatScore(shown.score) : '–'}"
  title={shown ? formatScore(shown.score) : ''}
>
  <div class="white" style:transform="scaleY({whitePercent / 100})"></div>
  <!-- O número fica na ponta de quem está melhor, sobre a cor dele. -->
  <span class={whiteAhead ? 'white-label' : 'black-label'}>{label}</span>
</div>

<style>
  .bar {
    position: relative;
    flex: none;
    width: var(--bar-width);
    overflow: hidden;
    border-radius: 4px;
    background: var(--eval-black);
  }

  .white {
    position: absolute;
    inset: 0;
    background: var(--eval-white);
    transform-origin: bottom;
    transition: transform 0.45s ease-out;
  }

  .flipped .white {
    transform-origin: top;
  }

  span {
    position: absolute;
    left: 0;
    right: 0;
    font-size: 11px;
    font-weight: 700;
    text-align: center;
  }

  .white-label {
    bottom: 5px;
    color: var(--eval-black);
  }

  .black-label {
    top: 5px;
    color: var(--eval-white);
  }

  .flipped .white-label {
    top: 5px;
    bottom: auto;
  }

  .flipped .black-label {
    top: auto;
    bottom: 5px;
  }
</style>
