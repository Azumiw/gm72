<script lang="ts">
  import * as api from '../api';
  import type { CommandError, GameSummary } from '../api';
  import { describeError, toCommandError } from '../errors';
  import { formatPgnDate, t } from '../i18n/index.svelte';
  import { analysis } from '../stores/analysis.svelte';
  import { app } from '../stores/app.svelte';

  let text = $state('');
  let error = $state.raw<CommandError | null>(null);
  let games = $state.raw<GameSummary[]>([]);
  let busy = $state(false);

  async function run(load: () => Promise<GameSummary[] | null>) {
    if (busy) return;
    busy = true;
    error = null;
    try {
      const found = await load();
      if (!found) return;
      if (found.length > 1) games = found;
      else if (found[0]) await choose(found[0]);
    } catch (thrown) {
      error = toCommandError(thrown);
    } finally {
      busy = false;
    }
  }

  async function choose(game: GameSummary) {
    if (game.error) {
      error = game.error;
      return;
    }
    try {
      await analysis.open(game);
      if (!analysis.game) return;
      app.tab = 'game';
      // A tela continua montada; na volta, ela deve estar pronta para outra partida.
      text = '';
      games = [];
    } catch (thrown) {
      error = toCommandError(thrown);
    }
  }

  function submitWithKeyboard(event: KeyboardEvent) {
    if (event.key === 'Enter' && event.ctrlKey) void run(() => api.importText(text));
  }
</script>

<section>
  {#if games.length > 0}
    <h1>{t('import.choose', { count: games.length })}</h1>
    <ul>
      {#each games as game, index (index)}
        <li>
          <button onclick={() => choose(game)} disabled={game.error !== null}>
            <span class="players">
              {game.tags.white || t('common.white')} – {game.tags.black || t('common.black')}
            </span>
            <span class="muted details">
              {#if game.error}
                {describeError(game.error)}
              {:else}
                {[game.tags.result, formatPgnDate(game.tags.date), game.tags.event, t('import.moves', { count: game.move_count })]
                  .filter(Boolean)
                  .join(' · ')}
              {/if}
            </span>
          </button>
        </li>
      {/each}
    </ul>
    <div class="actions">
      <button class="button" onclick={() => ((games = []), (error = null))}>{t('import.back')}</button>
    </div>
  {:else}
    <h1>{t('import.title')}</h1>
    <p class="muted">{t('import.subtitle')}</p>
    <textarea
      class="field"
      bind:value={text}
      onkeydown={submitWithKeyboard}
      placeholder={t('import.placeholder')}
      aria-label={t('import.label')}
      spellcheck="false"
    ></textarea>
    {#if error}<p class="message" role="alert">{describeError(error)}</p>{/if}
    <div class="actions">
      <button class="button primary" onclick={() => run(() => api.importText(text))} disabled={busy}>
        {t('import.analyze')}
      </button>
      <button class="button" onclick={() => run(() => api.importFile(t('import.file_filter')))} disabled={busy}>
        {t('import.open_file')}
      </button>
    </div>
  {/if}
</section>

<style>
  section {
    display: flex;
    flex-direction: column;
    gap: 14px;
    width: min(680px, 100% - 48px);
    height: 100%;
    margin: 0 auto;
    padding: 5vh 0 32px;
  }

  p {
    line-height: 1.5;
  }

  textarea {
    flex: 0 1 320px;
    min-height: 120px;
    padding: 14px;
    background: var(--panel);
    font-family: Consolas, 'Cascadia Mono', monospace;
    line-height: 1.5;
    resize: none;
  }

  .actions {
    display: flex;
    gap: 10px;
  }

  ul {
    flex: 0 1 auto;
    min-height: 0;
    margin: 0;
    padding: 0;
    overflow-y: auto;
    border-radius: var(--radius);
    background: var(--panel);
    list-style: none;
  }

  li {
    /* Arquivos com centenas de partidas continuam leves: só o visível é desenhado. */
    content-visibility: auto;
    contain-intrinsic-size: auto 60px;
  }

  li button {
    display: grid;
    gap: 3px;
    width: 100%;
    padding: 10px 14px;
    border-bottom: 1px solid var(--border);
    text-align: left;
  }

  li button:hover:not(:disabled) {
    background: var(--panel-hover);
  }

  li button:disabled {
    opacity: 0.75;
  }

  .players {
    font-weight: 600;
  }

  .details {
    font-size: 13px;
  }
</style>
