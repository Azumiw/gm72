import { expect, test } from 'vitest';
import { splitSquares } from './squares';

const cited = (text: string) => splitSquares(text).flatMap((part) => (part.square ? [[part.text, part.square]] : []));

test('acha as casas, com o nome da peça quando ele está junto', () => {
  expect(cited('O bispo sai antes que o peão de e7 feche a porta. Em f5 ele tem ar.')).toEqual([
    ['peão de e7', 'e7'],
    ['f5', 'f5'],
  ]);
  expect(cited('The e7 pawn and the knight on c3.')).toEqual([
    ['e7 pawn', 'e7'],
    ['knight on c3', 'c3'],
  ]);
  expect(cited('Peão em d4 ou e4/e5.')).toEqual([
    ['Peão em d4', 'd4'],
    ['e4', 'e4'],
    ['e5', 'e5'],
  ]);
});

test('não confunde lances e palavras com casas', () => {
  expect(cited('Nxe4 e dxe5, 1e4, h9, aula 2')).toEqual([]);
});

test('as partes juntas devolvem o texto inteiro', () => {
  const text = 'Peão de e7, dama em d5 e fim.';
  expect(splitSquares(text).map((part) => part.text).join('')).toBe(text);
});
