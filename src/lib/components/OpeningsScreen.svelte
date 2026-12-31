<script lang="ts">
  import type { ChapterSummary, OpeningSummary } from '../api';
  import { describeError } from '../errors';
  import { inLanguage, t } from '../i18n/index.svelte';
  import { coach } from '../stores/coach.svelte';
  import CoachScreen from './CoachScreen.svelte';
  import GuidedScreen from './GuidedScreen.svelte';
  import { trainer } from '../stores/trainer.svelte';
  import PieceIcon from './PieceIcon.svelte';
  import PlayScreen from './PlayScreen.svelte';
  import { play } from '../stores/play.svelte';
  import { progress } from '../stores/progress.svelte';
  import ProgressPanel from './ProgressPanel.svelte';
  import TrainerScreen from './TrainerScreen.svelte';
  import TrainerSetup from './TrainerSetup.svelte';

  void coach.load();

  $effect(() => {
    // Ao voltar de uma aula ou de um treino, o progresso pode ter mudado.
    if (coach.lesson || trainer.opening || play.start) return;
    for (const opening of coach.openings) void progress.load(opening.id, coach.side);
  });

  /** Como cada capítulo aparece na lista. Só a trilha convida a continuar. */
  function chapterMark(opening: OpeningSummary, chapter: ChapterSummary): 'seen' | 'start_here' | 'next_here' | null {
    const seen = progress.of(opening.id, coach.side)?.lessons;
    if (!seen) return null;
    if (seen.includes(chapter.id)) return 'seen';
    const trail = opening[coach.side].filter((other) => other.guided);
    if (chapter !== trail.find((other) => !seen.includes(other.id))) return null;
    return chapter === trail[0] ? 'start_here' : 'next_here';
  }
</script>

{#snippet lesson(opening: OpeningSummary, chapter: ChapterSummary, number: number)}
  {const mark = $derived(chapterMark(opening, chapter))}
  <li>
    <button onclick={() => void coach.open(opening.id, chapter.id)}>
      <span class="number numbers">{number}</span>
      <span class="chapter">{inLanguage(chapter.name)}</span>
      {#if mark}<span class={['mark', { seen: mark === 'seen' }]}>{t(`openings.${mark}`)}</span>{/if}
    </button>
    {#if chapter.guided}
      <button class="alone" onclick={() => void coach.open(opening.id, chapter.id, 'alone')}>{t('guided.play_alone')}</button>
    {/if}
  </li>
{/snippet}

{#if play.start}
  <PlayScreen />
{:else if coach.lesson?.guided}
  <GuidedScreen />
{:else if coach.lesson}
  <CoachScreen />
{:else if trainer.opening}
  <TrainerScreen />
{:else}
  <div class="page">
    <div class="title">
      <h1>{t('openings.title')}</h1>
      <p class="muted">{t('openings.subtitle')}</p>
    </div>
    {#if coach.error}<p class="message" role="alert">{describeError(coach.error)}</p>{/if}
    {#each coach.openings as opening (opening.id)}
      <h2>{inLanguage(opening.name)}</h2>
      <div class="options" role="radiogroup" aria-label={t('openings.side')}>
        {#each ['black', 'white'] as const as side (side)}
          <button class="option" role="radio" aria-checked={coach.side === side} onclick={() => (coach.side = side)}>
            <span class="piece"><PieceIcon piece="queen" color={side} /></span>
            <span class="words">
              <strong>{t(`openings.${side}`)}</strong>
              <span class="muted">{t(`openings.${side}_hint`, { opening: inLanguage(opening.name) })}</span>
            </span>
          </button>
        {/each}
      </div>
      <div class="modes" role="tablist" aria-label={t('openings.mode')}>
        {#each ['coach', 'trainer', 'progress'] as const as option (option)}
          <button role="tab" aria-selected={coach.mode === option} onclick={() => (coach.mode = option)}>{t(`openings.${option}`)}</button>
        {/each}
      </div>
      {#if coach.mode === 'trainer'}
        <TrainerSetup opening={opening.id} />
      {:else if coach.mode === 'progress'}
        <ProgressPanel opening={opening.id} trail={opening[coach.side].filter((chapter) => chapter.guided).map((chapter) => chapter.id)} />
      {:else}
        {const trail = $derived(opening[coach.side].filter((chapter) => chapter.guided))}
        {const others = $derived(opening[coach.side].filter((chapter) => !chapter.guided))}
        <ol>
          {#each trail as chapter, index (chapter.id)}{@render lesson(opening, chapter, index + 1)}{/each}
        </ol>
        {#if others.length > 0}
          <details>
            <summary>{t('openings.more')} <span class="muted">({others.length})</span></summary>
            <p class="muted">{t('openings.more_hint')}</p>
            <ol>
              {#each others as chapter, index (chapter.id)}{@render lesson(opening, chapter, trail.length + index + 1)}{/each}
            </ol>
          </details>
        {/if}
      {/if}
    {/each}
    <p class="note muted">{t('openings.ai_note')}</p>
  </div>
{/if}

<style>
  .title {
    display: grid;
    gap: 6px;
  }

  h2 {
    margin-top: 6px;
    font-size: 20px;
  }

  .modes {
    display: flex;
    gap: 4px;
    border-bottom: 1px solid var(--border);
  }

  .modes button {
    padding: 8px 16px;
    color: var(--text-muted);
    font-weight: 600;
  }

  .modes button:hover {
    color: var(--text);
  }

  .modes button[aria-selected='true'] {
    box-shadow: inset 0 -3px 0 var(--accent);
    color: var(--text);
  }

  .piece {
    font-size: 30px;
    line-height: 1;
  }

  ol {
    display: grid;
    gap: 2px;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    gap: 4px;
  }

  li .alone {
    flex: none;
    width: auto;
    color: var(--text-muted);
    font-size: 14px;
  }

  li .alone:hover {
    color: var(--text);
  }

  li button {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 11px 12px;
    border-radius: var(--radius);
    font-weight: 600;
    text-align: left;
  }

  li button:hover {
    background: var(--panel-raised);
  }

  .number {
    width: 20px;
    color: var(--text-muted);
    text-align: right;
  }

  .mark {
    margin-left: auto;
    color: var(--accent);
    font-size: 13px;
    white-space: nowrap;
  }

  .mark.seen {
    color: var(--text-muted);
    font-weight: 400;
  }

  .note {
    font-size: 13px;
  }

  details {
    margin-top: 14px;
  }

  summary {
    padding: 8px 4px;
    border-radius: var(--radius);
    font-weight: 600;
    cursor: pointer;
  }

  summary:hover {
    color: var(--accent);
  }

  details p {
    margin: 0 4px 10px;
    font-size: 14px;
  }
</style>
