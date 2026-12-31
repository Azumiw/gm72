<script lang="ts">
  import AnalysisScreen from './lib/components/AnalysisScreen.svelte';
  import HistoryScreen from './lib/components/HistoryScreen.svelte';
  import NickDialog from './lib/components/NickDialog.svelte';
  import ImportScreen from './lib/components/ImportScreen.svelte';
  import OpeningsScreen from './lib/components/OpeningsScreen.svelte';
  import SettingsScreen from './lib/components/SettingsScreen.svelte';
  import { t } from './lib/i18n/index.svelte';
  import { analysis } from './lib/stores/analysis.svelte';
  import { app, type Tab } from './lib/stores/app.svelte';

  const TABS: Tab[] = ['new', 'game', 'openings', 'history', 'settings'];
</script>

<div class="app">
  <header>
    <span class="logo">gm<b>72</b></span>
    <nav>
      {#each TABS as tab (tab)}
        <button
          onclick={() => (app.tab = tab)}
          disabled={tab === 'game' && !analysis.game}
          aria-current={app.tab === tab ? 'page' : undefined}
        >
          {t(`nav.${tab}`)}
        </button>
      {/each}
    </nav>
  </header>
  <main>
    <!-- Só fica escondida, para não perder um PGN colado ao visitar outra aba. -->
    <div class="import" hidden={app.tab !== 'new'}><ImportScreen /></div>
    {#if app.tab === 'game' && analysis.game}
      <AnalysisScreen />
    {:else if app.tab === 'openings'}
      <OpeningsScreen />
    {:else if app.tab === 'history'}
      <HistoryScreen />
    {:else if app.tab === 'settings'}
      <SettingsScreen />
    {/if}
  </main>
</div>
{#if app.settings && !app.settings.settings.player.asked}<NickDialog />{/if}

<style>
  .app {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    height: 100%;
  }

  header {
    display: flex;
    align-items: center;
    gap: 24px;
    padding: 6px 16px;
    background: var(--panel);
  }

  .logo {
    font-size: 21px;
    font-weight: 700;
    letter-spacing: -0.5px;
  }

  .logo b {
    color: var(--accent);
  }

  nav {
    display: flex;
    gap: 4px;
  }

  nav button {
    padding: 8px 12px;
    border-radius: var(--radius);
    color: var(--text-muted);
    font-weight: 600;
  }

  nav button:hover:not(:disabled) {
    background: var(--panel-raised);
    color: var(--text);
  }

  nav button[aria-current] {
    background: var(--panel-raised);
    color: var(--text);
    box-shadow: inset 0 -2px 0 var(--accent);
  }

  main {
    min-height: 0;
  }

  .import {
    height: 100%;
  }

  .import[hidden] {
    display: none;
  }
</style>
