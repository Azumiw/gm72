<script lang="ts">
  import { describeError } from '../errors';
  import { inLanguage, t } from '../i18n/index.svelte';
  import { coach } from '../stores/coach.svelte';
  import CoachScreen from './CoachScreen.svelte';
  import { trainer } from '../stores/trainer.svelte';
  import PieceIcon from './PieceIcon.svelte';
  import TrainerScreen from './TrainerScreen.svelte';
  import TrainerSetup from './TrainerSetup.svelte';

  let mode = $state<'coach' | 'trainer'>('coach');

  void coach.load();
</script>

{#if coach.lesson}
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
        {#each ['coach', 'trainer'] as const as option (option)}
          <button role="tab" aria-selected={mode === option} onclick={() => (mode = option)}>{t(`openings.${option}`)}</button>
        {/each}
      </div>
      {#if mode === 'trainer'}
        <TrainerSetup opening={opening.id} />
      {:else}
        <ol>
          {#each opening[coach.side] as chapter, index (chapter.id)}
            <li>
              <button onclick={() => void coach.open(opening.id, chapter.id)}>
                <span class="number numbers">{index + 1}</span>
                <span class="chapter">{inLanguage(chapter.name)}</span>
                {#if index === 0}<span class="start">{t('openings.start_here')}</span>{/if}
              </button>
            </li>
          {/each}
        </ol>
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

  .start {
    margin-left: auto;
    color: var(--accent);
    font-size: 13px;
  }

  .note {
    font-size: 13px;
  }
</style>
