import type { CommandError } from './api';
import { isTextKey, t } from './i18n/index.svelte';

/** Qualquer coisa lançada vira um erro que sabemos mostrar. */
export function toCommandError(thrown: unknown): CommandError {
  if (typeof thrown === 'object' && thrown !== null && 'code' in thrown) return thrown as CommandError;
  return { code: 'unexpected', detail: String(thrown) };
}

/** Frase no idioma atual, dizendo o lance quando o erro tem um. */
export function describeError(error: CommandError): string {
  const values: Record<string, string> = {};
  for (const [name, value] of Object.entries(error)) values[name] = String(value);

  const key = `error.${error.code}`;
  let message = t(isTextKey(key) ? key : 'error.unexpected', values);
  if (typeof error.number === 'number') {
    const side = t(error.black ? 'common.black' : 'common.white').toLowerCase();
    message = t('error.at_move', { number: error.number, side }) + message;
  }
  if (typeof error.detail === 'string') message += ` ${t('error.detail', { detail: error.detail })}`;
  return message;
}
