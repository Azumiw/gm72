// Lê um arquivo de partidas do Lichess (.pgn.zst) e guarda só as Escandinavas
// (1.e4 d5) sem bullet, uma por linha: "média de rating<TAB>resultado<TAB>lances".
// Uso: node scripts/aberturas/1-extrair.mjs <entrada.pgn.zst> <saida.tsv>
// Funciona também com um arquivo cortado no meio: usa o que der para ler.
import { createReadStream, createWriteStream } from 'node:fs';
import { createInterface } from 'node:readline';
import { createZstdDecompress } from 'node:zlib';

const MAX_PLIES = 24;
const [input, output] = process.argv.slice(2);
const zstd = createZstdDecompress();
const lines = createInterface({ input: zstd, crlfDelay: Infinity });
createReadStream(input).pipe(zstd);
const out = createWriteStream(output);

let tags = {};
let games = 0;
let kept = 0;
try {
  for await (const line of lines) {
    if (line.startsWith('[')) {
      const tag = line.match(/^\[(\w+) "(.*)"/);
      if (tag) tags[tag[1]] = tag[2];
    } else if (line) {
      games++;
      if (line.startsWith('1. e4') && /Blitz|Rapid|Classical/.test(tags.Event ?? '')) {
        const moves = line
          .replace(/\{[^}]*\}/g, '')
          .replace(/\d+\.+/g, '')
          .replace(/[?!]/g, '')
          .split(/\s+/)
          .filter((word) => word && !/^(1-0|0-1|1\/2-1\/2|\*)$/.test(word));
        const rating = (Number(tags.WhiteElo) + Number(tags.BlackElo)) / 2;
        if (moves[1] === 'd5' && rating) {
          out.write(`${rating}\t${tags.Result}\t${moves.slice(0, MAX_PLIES).join(' ')}\n`);
          kept++;
        }
      }
      tags = {};
    }
  }
} catch (error) {
  // O fim de um arquivo cortado aparece assim. Outro erro é um problema de verdade.
  if (error.code !== 'Z_BUF_ERROR') throw error;
}
out.end();
console.log(`${games} partidas lidas, ${kept} Escandinavas guardadas`);
