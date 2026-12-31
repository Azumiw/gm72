<script lang="ts">
  import { onMount } from 'svelte';
  import * as api from '../api';
  import { t } from '../i18n/index.svelte';
  import { analysis } from '../stores/analysis.svelte';
  import { app } from '../stores/app.svelte';

  /** A partida no histórico. */
  let { id }: { id: number } = $props();

  let question = $state.raw<api.NickQuestion | null>(null);
  let goodbye = $state(false);

  onMount(async () => {
    try {
      question = await api.nickQuestion(id);
    } catch (error) {
      // É só uma sugestão: sem ela a partida continua igual.
      console.error(error);
    }
  });

  async function accept(site: api.Site, name: string) {
    question = null;
    await app.savePlayer({ [site]: name });
    analysis.flipped = analysis.game?.tags.black === name;
  }

  function refuse(names: string[]) {
    question = null;
    void app.savePlayer({ refused: [...(app.settings?.settings.player.refused ?? []), ...names] });
  }

  function never() {
    question = null;
    goodbye = true;
    void app.savePlayer({ never: true });
  }
</script>

{#if goodbye}
  <p class="nick" role="status">{t('nick.goodbye')}</p>
{:else if question}
  {const asked = $derived(question)}
  {const single = $derived(asked.names.length === 1)}
  <section class="nick" aria-label={t('nick.title')}>
    <p>
      {#if single}{t('nick.are_you')} <strong>{asked.names[0]}</strong>?{:else}{t('nick.which')}{/if}
    </p>
    <div class="answers">
      {#each asked.names as name (name)}
        <button class="button" onclick={() => void accept(asked.site, name)}>{single ? t('nick.yes') : name}</button>
      {/each}
      <button class="button" onclick={() => refuse(asked.names)}>{t(single ? 'nick.no' : 'nick.neither')}</button>
      <button class="never" onclick={never}>{t('nick.never')}</button>
    </div>
  </section>
{/if}

<style>
  .nick {
    display: grid;
    gap: 8px;
    padding: 10px 12px;
    border-radius: var(--radius);
    background: var(--panel-raised);
    font-size: 14px;
    line-height: 1.4;
  }

  p {
    overflow-wrap: anywhere;
  }

  .answers {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }

  .button {
    padding: 5px 10px;
    background: var(--panel-hover);
  }

  .never {
    padding: 5px 6px;
    border-radius: var(--radius);
    color: var(--text-muted);
  }

  .never:hover {
    color: var(--text);
  }
</style>
