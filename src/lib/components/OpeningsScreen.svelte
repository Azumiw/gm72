<script lang="ts">
  import { describeError } from '../errors';
  import { inLanguage, t } from '../i18n/index.svelte';
  import { coach } from '../stores/coach.svelte';
  import CoachScreen from './CoachScreen.svelte';
  import PieceIcon from './PieceIcon.svelte';

  void coach.load();
</script>

{#if coach.lesson}
  <CoachScreen />
{:else}
  <div class="page">
    <div class="title">
      <h1>{t('openings.title')}</h1>
      <p class="muted">{t('openings.subtitle')}</p>
    </div>
    {#if coach.error}<p class="message" role="alert">{describeError(coach.error)}</p>{/if}
    {#each coach.openings as opening (opening.id)}
      <h2>{inLanguage(opening.name)}</h2>
      <div class="sides" role="radiogroup" aria-label={t('openings.side')}>
        {#each ['black', 'white'] as const as side (side)}
          <button role="radio" aria-checked={coach.side === side} onclick={() => (coach.side = side)}>
            <span class="piece"><PieceIcon piece="queen" color={side} /></span>
            <span>
              <strong>{t(`openings.${side}`)}</strong>
              <span class="muted">{t(`openings.${side}_hint`, { opening: inLanguage(opening.name) })}</span>
            </span>
          </button>
        {/each}
      </div>
      <h3>{t('openings.chapters')}</h3>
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

  h3 {
    margin-bottom: -10px;
    font-size: 15px;
  }

  .sides {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
  }

  .sides button {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 12px;
    border-radius: var(--radius);
    background: var(--panel);
    text-align: left;
  }

  .sides button:hover {
    background: var(--panel-raised);
  }

  .sides button[aria-checked='true'] {
    background: var(--panel-raised);
    box-shadow: inset 0 0 0 2px var(--accent);
  }

  .sides button > span:last-child {
    display: grid;
    gap: 2px;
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
