<script lang="ts">
  import { onMount } from 'svelte';
  import * as api from '../api';
  import { describeError } from '../errors';
  import { t } from '../i18n/index.svelte';
  import { SITES } from '../sites';
  import { app } from '../stores/app.svelte';

  // A única janela por cima do app: aparece uma vez e nada nela é obrigatório.
  let dialog: HTMLDialogElement;
  const nicks = $state({ chesscom: '', lichess: '' });

  onMount(async () => {
    dialog.showModal();
    try {
      const repeated = await api.repeatedNicks();
      for (const [site] of SITES) nicks[site] ||= repeated[site] ?? '';
    } catch (error) {
      // Sem o histórico, os campos só começam vazios.
      console.error(error);
    }
  });

  const answer = (event: Event, values: Partial<typeof nicks>) => {
    event.preventDefault();
    void app.savePlayer({ ...values, asked: true });
  };
</script>

<dialog bind:this={dialog} aria-labelledby="nick-title" oncancel={(event) => answer(event, {})}>
  <form onsubmit={(event) => answer(event, nicks)}>
    <h2 id="nick-title">{t('nick.title')}</h2>
    <p>{t('nick.intro')}</p>
    {#if app.settingsError}<p class="message" role="alert">{describeError(app.settingsError)}</p>{/if}
    <div class="fields">
      {#each SITES as [site, name] (site)}
        <label for="nick-{site}">{name}</label>
        <input id="nick-{site}" class="field" maxlength="50" spellcheck="false" autocomplete="off" bind:value={nicks[site]} />
      {/each}
    </div>
    <p class="muted">{t('nick.private')}</p>
    <div class="buttons">
      <button type="button" class="later" onclick={(event) => answer(event, {})}>{t('nick.later')}</button>
      <button class="button primary">{t('nick.save')}</button>
    </div>
  </form>
</dialog>

<style>
  dialog {
    width: min(440px, 90vw);
    padding: 24px;
    border: 1px solid var(--border);
    border-radius: 12px;
    background: var(--panel);
    color: var(--text);
  }

  dialog::backdrop {
    background: var(--backdrop);
  }

  form {
    display: grid;
    gap: 16px;
  }

  h2 {
    font-size: 21px;
  }

  p {
    line-height: 1.5;
  }

  .fields {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 10px 14px;
    align-items: center;
  }

  label {
    font-weight: 600;
  }

  .muted {
    font-size: 13px;
  }

  .buttons {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }

  .later {
    padding: 9px 4px;
    border-radius: var(--radius);
    color: var(--text-muted);
    font-weight: 600;
  }

  .later:hover {
    color: var(--text);
  }
</style>
