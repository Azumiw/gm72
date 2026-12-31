<script lang="ts">
  import type { Settings } from '../api';
  import { describeError } from '../errors';
  import { LANGUAGE_NAMES, t } from '../i18n/index.svelte';
  import { app } from '../stores/app.svelte';
  import { SITES } from '../sites';
  import AboutSection from './AboutSection.svelte';
  import QualitySelect from './QualitySelect.svelte';
  import VolumeSlider from './VolumeSlider.svelte';

  /** Potências de 2 entre os limites do PC, com o valor atual sempre presente. */
  const memoryOptions = $derived.by(() => {
    if (!app.settings) return [];
    const { hardware, min_hash_mb, settings } = app.settings;
    const options = new Set([settings.hash_mb ?? hardware.recommended_hash_mb]);
    for (let size = min_hash_mb; size <= hardware.max_hash_mb; size *= 2) options.add(size);
    return [...options].sort((a, b) => a - b);
  });

  function saveThreads(input: HTMLInputElement) {
    if (!app.settings) return;
    const { recommended_threads, max_threads } = app.settings.hardware;
    const typed = Math.round(input.valueAsNumber);
    const threads = Number.isNaN(typed) ? recommended_threads : Math.min(Math.max(typed, 1), max_threads);
    input.value = String(threads);
    void app.save({ threads });
  }
</script>

<section class="page">
  <h1>{t('settings.title')}</h1>
  {#if app.settings}
    <div class="settings">
      {#if app.settingsError}<p class="message" role="alert">{describeError(app.settingsError)}</p>{/if}

      <label for="language">{t('settings.language')}</label>
      <select
        id="language"
        class="field"
        value={app.settings.settings.language}
        onchange={(event) => app.save({ language: event.currentTarget.value as Settings['language'] })}
      >
        <option value="auto">{t('settings.language_auto', { language: LANGUAGE_NAMES[app.settings.system_language] })}</option>
        {#each Object.entries(LANGUAGE_NAMES) as [code, name] (code)}<option value={code}>{name}</option>{/each}
      </select>

      <label for="volume">{t('settings.volume')}</label>
      <VolumeSlider id="volume" />

      <div>
        <label for="extra-sounds">{t('settings.extra_sounds')}</label>
        <p class="muted">{t('settings.extra_sounds_hint')}</p>
      </div>
      <input
        id="extra-sounds"
        type="checkbox"
        checked={app.settings.settings.extra_sounds}
        onchange={(event) => app.save({ extra_sounds: event.currentTarget.checked })}
      />

      <div>
        <label for="premove">{t('settings.premove')}</label>
        <p class="muted">{t('settings.premove_hint')}</p>
      </div>
      <input
        id="premove"
        type="checkbox"
        checked={app.settings.settings.premove}
        onchange={(event) => app.save({ premove: event.currentTarget.checked })}
      />

      {#each SITES as [site, name] (site)}
        <div>
          <label for={site}>{t('nick.field', { site: name })}</label>
          <p class="muted">{t('nick.field_hint')}</p>
        </div>
        <input
          id={site}
          class="field"
          maxlength="50"
          spellcheck="false"
          autocomplete="off"
          value={app.settings.settings.player[site]}
          onchange={(event) => app.savePlayer({ [site]: event.currentTarget.value })}
        />
      {/each}

      <div>
        <label for="app-games">{t('settings.app_games')}</label>
        <p class="muted">{t('settings.app_games_hint')}</p>
      </div>
      <input
        id="app-games"
        type="checkbox"
        checked={app.settings.settings.count_app_games}
        onchange={(event) => app.save({ count_app_games: event.currentTarget.checked })}
      />

      <div>
        <span>{t('settings.quality')}</span>
        <p class="muted">{t('settings.quality_hint')}</p>
      </div>
      <QualitySelect value={app.settings.settings.quality} label={t('settings.quality')} onchange={(quality) => app.save({ quality })} />

      <div>
        <label for="threads">{t('settings.threads')}</label>
        <p class="muted">{t('settings.threads_hint', { value: app.settings.hardware.recommended_threads })}</p>
      </div>
      <input
        id="threads"
        class="field"
        type="number"
        min="1"
        max={app.settings.hardware.max_threads}
        value={app.settings.settings.threads ?? app.settings.hardware.recommended_threads}
        onchange={(event) => saveThreads(event.currentTarget)}
      />

      <div>
        <label for="memory">{t('settings.memory')}</label>
        <p class="muted">{t('settings.memory_hint', { value: app.settings.hardware.recommended_hash_mb })}</p>
      </div>
      <select
        id="memory"
        class="field"
        value={app.settings.settings.hash_mb ?? app.settings.hardware.recommended_hash_mb}
        onchange={(event) => app.save({ hash_mb: Number(event.currentTarget.value) })}
      >
        {#each memoryOptions as size (size)}<option value={size}>{size} MB</option>{/each}
      </select>

      <button class="button" onclick={() => app.resetEngineSettings()}>{t('settings.reset')}</button>
    </div>
  {/if}
  <AboutSection />
</section>

<style>
  .settings {
    display: grid;
    grid-template-columns: 1fr 190px;
    gap: 20px 16px;
    align-items: center;
  }

  .message {
    grid-column: 1 / -1;
  }

  label,
  span {
    font-weight: 600;
  }

  p {
    margin-top: 2px;
    font-size: 13px;
    line-height: 1.4;
  }

  .field,
  .settings :global(select) {
    width: 100%;
  }

  input[type='checkbox'] {
    justify-self: start;
    width: 20px;
    height: 20px;
    accent-color: var(--accent);
  }

  .button {
    justify-self: start;
  }
</style>
