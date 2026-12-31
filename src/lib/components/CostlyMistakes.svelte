<script lang="ts">
  import { onMount } from 'svelte';
  import * as api from '../api';
  import type { CommandError, CostlyMove, MistakesOverview } from '../api';
  import { describeError, toCommandError } from '../errors';
  import { formatPgnDate, t } from '../i18n/index.svelte';
  import { app } from '../stores/app.svelte';
  import MoveText from './MoveText.svelte';

  /** `onopen` abre uma partida na posição antes do erro. */
  let { onopen }: { onopen: (move: CostlyMove) => void } = $props();

  let overview = $state.raw<MistakesOverview | null>(null);
  let error = $state.raw<CommandError | null>(null);
  let listing = $state(false);

  onMount(async () => {
    try {
      overview = await api.costlyMistakes();
    } catch (thrown) {
      error = toCommandError(thrown);
    }
  });
</script>

{#if error}
  <p class="message" role="alert">{describeError(error)}</p>
{:else if overview?.state === 'needs_nick'}
  <p class="muted hint">
    {t('mistakes.needs_nick')}
    <button class="link" onclick={() => (app.tab = 'settings')}>{t('mistakes.add_nick')}</button>
  </p>
{:else if overview && overview.state !== 'off'}
  <section aria-labelledby="mistakes">
    {#if overview.state === 'few_games'}
      <h2 id="mistakes">{t('mistakes.title')}</h2>
      <p>{t(overview.missing === 1 ? 'mistakes.few_games_one' : 'mistakes.few_games', { missing: overview.missing })}</p>
    {:else if overview.state === 'nothing_repeated'}
      <h2 id="mistakes">{t('mistakes.title')}</h2>
      <p>{t('mistakes.nothing_repeated')}</p>
    {:else}
      {const names = $derived(overview.kinds.map(({ kind }) => t(`mistakes.name_${kind}`)))}
      {const several = $derived(overview.kinds.length > 1)}
      <h2 id="mistakes">{t('mistakes.title')}: {names.join(t('mistakes.and'))}</h2>
      {#each overview.kinds as { kind, games } (kind)}
        <p>{t('mistakes.sentence', { count: games, games: overview.games, what: t(`mistakes.what_${kind}`) })}</p>
      {/each}
      <button class="button" aria-expanded={listing} onclick={() => (listing = !listing)}>
        {t(listing ? 'mistakes.hide_moves' : 'mistakes.show_moves')}
      </button>
      {#if listing}
        <p class="muted">{t('mistakes.list_hint')}</p>
        <ol>
          {#each overview.moves as move (`${move.game} ${move.ply}`)}
            <li>
              <button onclick={() => onopen(move)}>
                <strong><MoveText move={move.played} /></strong>
                <span class="muted">
                  {t('mistakes.against', { opponent: move.opponent || '?' })}{#if move.date}{' · '}<span class="numbers">{formatPgnDate(move.date)}</span>{/if}{#if several}{' · '}{t(`mistakes.name_${move.kind}`)}{/if}
                </span>
              </button>
            </li>
          {/each}
        </ol>
      {/if}
    {/if}
  </section>
{/if}

<style>
  section {
    display: grid;
    justify-items: start;
    gap: 8px;
    padding: 14px 16px;
    border-radius: 12px;
    background: var(--panel);
    line-height: 1.5;
  }

  h2 {
    font-size: 17px;
    line-height: 1.35;
  }

  .hint {
    font-size: 14px;
  }

  .link {
    color: inherit;
    text-decoration: underline;
    text-underline-offset: 3px;
  }

  .link:hover {
    color: var(--text);
  }

  .button {
    margin-top: 4px;
  }

  ol {
    width: 100%;
    max-height: 320px;
    margin: 0;
    padding: 2px;
    overflow-y: auto;
    list-style: none;
  }

  li button {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 2px 16px;
    width: 100%;
    padding: 7px 10px;
    border-radius: 5px;
    text-align: left;
  }

  li:nth-child(odd) button {
    background: var(--panel-raised);
  }

  li button:hover {
    background: var(--panel-hover);
  }
</style>
