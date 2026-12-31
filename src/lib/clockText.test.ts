import { expect, test } from 'vitest';
import { clockText } from './clockText';

test('mostra décimos só nos últimos segundos', () => {
  expect([180_000, 185_001, 60_000, 10_000, 9_999, 450, 0].map(clockText)).toEqual(['3:00', '3:06', '1:00', '0:10', '0:09.9', '0:00.4', '0:00.0']);
});
