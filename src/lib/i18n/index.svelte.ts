// Textos e números no idioma escolhido. Nenhum texto visível fica fora dos .json.
import type { Score } from '../api';
import en from './en.json';
import ptBR from './pt-BR.json';

export type Language = 'pt-BR' | 'en';
export type TextKey = keyof typeof ptBR;

export const LANGUAGE_NAMES: Record<Language, string> = { 'pt-BR': 'Português', en: 'English' };

const TEXTS: Record<Language, Record<TextKey, string>> = { 'pt-BR': ptBR, en };

const current = $state<{ language: Language }>({ language: 'en' });

export function setLanguage(language: Language): void {
  current.language = language;
  document.documentElement.lang = language;
}

/** Texto traduzido. `{nome}` no texto é trocado pelo valor em `values`. */
export function t(key: TextKey, values: Record<string, string | number> = {}): string {
  return TEXTS[current.language][key].replace(/\{(\w+)\}/g, (whole, name: string) =>
    name in values ? String(values[name]) : whole,
  );
}

/** A versão no idioma atual de algo que já vem nos dois, como o material de aberturas. */
export function inLanguage<T>(value: { pt: T; en: T }): T {
  return current.language === 'pt-BR' ? value.pt : value.en;
}

export function isTextKey(key: string): key is TextKey {
  return key in ptBR;
}

export function formatNumber(value: number, decimals: number): string {
  return new Intl.NumberFormat(current.language, {
    minimumFractionDigits: decimals,
    maximumFractionDigits: decimals,
  }).format(value);
}

/** Precisão com uma casa, ou travessão quando a cor não jogou. */
export function formatAccuracy(value: number | null): string {
  return value === null ? '–' : formatNumber(value, 1);
}

/** Parte de um total: 0.23 vira "23%". */
export function formatShare(share: number): string {
  return new Intl.NumberFormat(current.language, { style: 'percent' }).format(share);
}

/** Avaliação com sinal: "+2,9", "−0,4", "M3", "−M3", "1-0". */
export function formatScore(score: Score): string {
  switch (score.kind) {
    case 'cp': {
      const pawns = Math.abs(score.value) / 100;
      const text = formatNumber(pawns, 1);
      // Evita mostrar "−0,0".
      if (pawns < 0.05) return text;
      return (score.value > 0 ? '+' : '−') + text;
    }
    case 'mate':
      return (score.value > 0 ? '' : '−') + t('eval.mate', { moves: Math.abs(score.value) });
    case 'checkmate':
      return score.value.white_wins ? '1-0' : '0-1';
    case 'draw':
      return '½';
  }
}

/** Sigla do lance no idioma: "Nf3" vira "Cf3" em português. O PGN em si continua em inglês. */
export function formatSan(san: string): string {
  // As colunas são minúsculas e o roque usa "O", então só as peças casam aqui.
  return san.replace(/[KQRBN]/g, (letter) => t(`notation.${letter as 'K' | 'Q' | 'R' | 'B' | 'N'}`));
}

/** Data de um PGN ("1858.??.??"), que pode estar incompleta. */
export function formatPgnDate(date: string): string {
  const match = /^(\d{4})\.(\d{2})\.(\d{2})$/.exec(date);
  if (!match) return date.split('.').filter((part) => !part.includes('?')).join('.');
  const [, year, month, day] = match;
  return new Intl.DateTimeFormat(current.language, { dateStyle: 'short', timeZone: 'UTC' }).format(
    Date.UTC(Number(year), Number(month) - 1, Number(day)),
  );
}

export function formatTimestamp(secondsSince1970: number): string {
  return new Intl.DateTimeFormat(current.language, { dateStyle: 'short', timeStyle: 'short' }).format(
    secondsSince1970 * 1000,
  );
}
