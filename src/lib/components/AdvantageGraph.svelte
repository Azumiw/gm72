<script lang="ts">
  import type { MoveClass } from '../api';
  import { t } from '../i18n/index.svelte';
  import { analysis } from '../stores/analysis.svelte';

  /** Só os tropeços ganham ponto: marcar tudo esconderia o que importa. */
  const MARKED: (MoveClass | null)[] = ['inaccuracy', 'mistake', 'blunder'];

  const values = $derived(analysis.game?.positions.map((position) => position.evaluation?.white_win_percent ?? 50) ?? []);
  const lastPly = $derived(Math.max(1, values.length - 1));
  // A área clara cresce de baixo para cima, como a parte branca da barra.
  const area = $derived(
    `M0 100 ${values.map((value, ply) => `L${ply} ${100 - value}`).join(' ')} L${lastPly} 100 Z`,
  );
  const marks = $derived(
    (analysis.game?.moves ?? []).flatMap((move, index) =>
      MARKED.includes(move.class) ? [{ ply: index + 1, moveClass: move.class }] : [],
    ),
  );

  function jump(event: MouseEvent & { currentTarget: HTMLElement }) {
    // Acionado pelo teclado não há posição do ponteiro.
    if (event.detail === 0) return;
    const box = event.currentTarget.getBoundingClientRect();
    analysis.goTo(Math.round(((event.clientX - box.left) / box.width) * lastPly));
  }
</script>

<button class="graph" onclick={jump} aria-label={t('eval.graph')} title="{t('eval.graph')} ({t('eval.white_ahead')}). {t('eval.graph_hint')}">
  <svg viewBox="0 0 {lastPly} 100" preserveAspectRatio="none" aria-hidden="true">
    <path class="area" d={area} />
    <path class="middle" d="M0 50H{lastPly}" vector-effect="non-scaling-stroke" />
  </svg>
  <span class="cursor" style:left="{(analysis.ply / lastPly) * 100}%"></span>
  {#each marks as mark (mark.ply)}
    <span
      class="mark"
      style:left="{(mark.ply / lastPly) * 100}%"
      style:top="{100 - (values[mark.ply] ?? 50)}%"
      style:background="var(--class-{mark.moveClass})"
    ></span>
  {/each}
</button>

<style>
  .graph {
    position: relative;
    flex: none;
    display: block;
    width: 100%;
    height: 72px;
    padding: 0;
    border-radius: 6px;
    background: var(--eval-black);
  }

  svg {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: 6px;
  }

  .area {
    fill: var(--eval-white);
  }

  .middle {
    stroke: var(--eval-middle);
    stroke-width: 1;
  }

  .cursor {
    position: absolute;
    top: 0;
    bottom: 0;
    width: 2px;
    margin-left: -1px;
    background: var(--accent);
  }

  .mark {
    position: absolute;
    width: 9px;
    height: 9px;
    margin: -4.5px;
    border: 1px solid var(--panel);
    border-radius: 50%;
  }
</style>
