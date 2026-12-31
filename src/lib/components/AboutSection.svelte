<script lang="ts">
  import { getVersion } from '@tauri-apps/api/app';
  import licenseText from '../../../LICENSE?raw';
  import { t } from '../i18n/index.svelte';

  const STOCKFISH_SOURCE = 'https://github.com/official-stockfish/Stockfish/tree/sf_19';
</script>

<section>
  <h2>{t('about.title')}</h2>
  <p>
    <strong>{t('about.description')}</strong><br />
    {#await getVersion() then version}<span class="muted">{t('about.version', { version })}</span>{/await}
  </p>
  <p>{t('about.license')}</p>

  <h3>{t('about.engine')}</h3>
  <p>{t('about.engine_text')}<br /><span class="address">{STOCKFISH_SOURCE}</span></p>

  <h3>{t('about.credits')}</h3>
  <ul>
    <li>{t('about.board')}</li>
    <li>{t('about.openings')}</li>
    <li>{t('about.pieces')}</li>
    <li>{t('about.rules')}</li>
    <li>{t('about.others')}</li>
  </ul>

  <details>
    <summary>{t('about.full_license')}</summary>
    <pre>{licenseText}</pre>
  </details>
</section>

<style>
  section {
    display: grid;
    gap: 12px;
    margin-top: 12px;
    padding-top: 24px;
    border-top: 1px solid var(--border);
    line-height: 1.5;
    user-select: text;
  }

  h2 {
    font-size: 20px;
  }

  h3 {
    margin-top: 6px;
    font-size: 15px;
  }

  ul {
    display: grid;
    gap: 6px;
    margin: 0;
    padding-left: 20px;
  }

  .address {
    color: var(--accent);
    overflow-wrap: anywhere;
  }

  summary {
    cursor: pointer;
    font-weight: 600;
  }

  pre {
    max-height: 260px;
    overflow: auto;
    padding: 12px;
    border-radius: var(--radius);
    background: var(--panel-raised);
    font-size: 11px;
  }
</style>
