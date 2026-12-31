import { formatNumber } from './i18n/index.svelte';

/** Abaixo disto o relógio avisa que falta pouco. */
export const LOW_TIME = 20_000;

/** O tempo que resta, como num relógio: "3:05", e "0:09,4" nos últimos segundos. */
export function clockText(left: number): string {
  if (left < 10_000) return `0:0${formatNumber(Math.floor(left / 100) / 10, 1)}`;
  const seconds = Math.ceil(left / 1000);
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
}
