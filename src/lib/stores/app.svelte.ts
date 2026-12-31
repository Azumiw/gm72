// Estado geral: configurações, idioma e qual aba está aberta.
import * as api from '../api';
import type { CommandError, Player, Settings, SettingsView } from '../api';
import { toCommandError } from '../errors';
import { setLanguage } from '../i18n/index.svelte';

export type Tab = 'new' | 'game' | 'play' | 'openings' | 'history' | 'settings';

class AppStore {
  settings = $state.raw<SettingsView | null>(null);
  settingsError = $state.raw<CommandError | null>(null);
  tab = $state<Tab>('new');

  async load(): Promise<void> {
    this.#apply(await api.getSettings());
  }

  async save(changes: Partial<Settings>): Promise<void> {
    if (!this.settings) return;
    try {
      this.#apply(await api.saveSettings({ ...this.settings.settings, ...changes }));
      this.settingsError = null;
    } catch (thrown) {
      this.settingsError = toCommandError(thrown);
    }
  }

  /** Muda os nicks ou as respostas sobre eles. */
  async savePlayer(changes: Partial<Player>): Promise<void> {
    if (this.settings) await this.save({ player: { ...this.settings.settings.player, ...changes } });
  }

  /** O idioma é preferência pessoal, não ajuste de desempenho, então é mantido. */
  async resetEngineSettings(): Promise<void> {
    await this.save({ quality: 'normal', threads: null, hash_mb: null });
  }

  #apply(view: SettingsView): void {
    this.settings = view;
    setLanguage(view.settings.language === 'auto' ? view.system_language : view.settings.language);
  }
}

export const app = new AppStore();
