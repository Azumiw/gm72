import { beforeAll, expect, test, vi } from 'vitest';
import en from './en.json';
import { formatAccuracy, formatPgnDate, formatSan, formatScore, setLanguage, t } from './index.svelte';
import ptBR from './pt-BR.json';

beforeAll(() => {
  // Os testes rodam sem navegador; só o atributo "lang" da página é usado.
  vi.stubGlobal('document', { documentElement: { lang: '' } });
});

const placeholders = (text: string) => (text.match(/\{\w+\}/g) ?? []).sort();

test('os dois idiomas têm as mesmas chaves', () => {
  expect(Object.keys(en).sort()).toEqual(Object.keys(ptBR).sort());
});

test('os dois idiomas usam os mesmos valores em cada texto', () => {
  for (const [key, text] of Object.entries(ptBR)) {
    expect(text.trim(), key).not.toBe('');
    expect(placeholders(en[key as keyof typeof en]), key).toEqual(placeholders(text));
  }
});

test('números seguem o idioma', () => {
  setLanguage('pt-BR');
  expect(formatScore({ kind: 'cp', value: 290 })).toBe('+2,9');
  expect(formatScore({ kind: 'cp', value: -44 })).toBe('−0,4');
  expect(formatScore({ kind: 'cp', value: -3 })).toBe('0,0');
  expect(formatScore({ kind: 'mate', value: 3 })).toBe('M3');
  expect(formatScore({ kind: 'mate', value: -2 })).toBe('−M2');
  expect(formatAccuracy(87.654)).toBe('87,7');
  expect(formatAccuracy(null)).toBe('–');
  expect(formatPgnDate('1997.05.11')).toBe('11/05/1997');
  expect(formatPgnDate('1858.??.??')).toBe('1858');
  setLanguage('en');
  expect(formatScore({ kind: 'cp', value: 290 })).toBe('+2.9');
  expect(t('import.moves', { count: 17 })).toBe('17 moves');
});

test('siglas dos lances seguem o idioma', () => {
  const moves = ['e4', 'Nbd7', 'Bxb5+', 'Qb8+', 'Rd8#', 'Kxf2', 'bxa8=Q', 'O-O-O'];
  setLanguage('en');
  expect(moves.map(formatSan)).toEqual(moves);
  setLanguage('pt-BR');
  expect(moves.map(formatSan)).toEqual(['e4', 'Cbd7', 'Bxb5+', 'Db8+', 'Td8#', 'Rxf2', 'bxa8=D', 'O-O-O']);
});
