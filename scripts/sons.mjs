// Fabrica os sons das peças: `node scripts/sons.mjs`.
//
// Uma batida na madeira é a soma de poucas vibrações que somem depressa, cada
// uma no seu tom, mais um estalo muito curto no momento do contato. Os números
// abaixo são só desses tons; nada foi gravado nem copiado de outro programa.
import { mkdirSync, writeFileSync } from 'node:fs';

const RATE = 44100;
const FOLDER = new URL('../src/assets/sounds/', import.meta.url);

/** Ruído sempre igual, para o arquivo não mudar a cada execução. */
function noiseSource(seed) {
  let state = seed;
  return () => {
    state = (state * 1103515245 + 12345) % 2147483648;
    return state / 1073741824 - 1;
  };
}

/** `tones`: [frequência em Hz, volume, tempo em segundos até quase sumir]. */
function knock(samples, start, volume, tones, contact) {
  const noise = noiseSource(72);
  let smooth = 0;
  for (let index = Math.round(start * RATE); index < samples.length; index++) {
    const time = index / RATE - start;
    // Meio milésimo de segundo de subida: sem isso há um clique de computador.
    const attack = Math.min(time / 0.0005, 1);
    let value = 0;
    for (const [frequency, level, decay] of tones) {
      value += level * Math.sin(2 * Math.PI * frequency * time) * Math.exp(-time / (decay / 4));
    }
    smooth += (noise() - smooth) * contact.brightness;
    value += contact.level * smooth * Math.exp(-time / (contact.length / 4));
    samples[index] += value * volume * attack;
  }
}

/** Ajusta o volume e grava em WAV mono de 16 bits. */
function save(name, samples, peak) {
  const loudest = samples.reduce((most, value) => Math.max(most, Math.abs(value)), 0);
  const data = Buffer.alloc(44 + samples.length * 2);
  data.write('RIFF', 0);
  data.writeUInt32LE(36 + samples.length * 2, 4);
  data.write('WAVEfmt ', 8);
  data.writeUInt32LE(16, 16);
  data.writeUInt16LE(1, 20);
  data.writeUInt16LE(1, 22);
  data.writeUInt32LE(RATE, 24);
  data.writeUInt32LE(RATE * 2, 28);
  data.writeUInt16LE(2, 32);
  data.writeUInt16LE(16, 34);
  data.write('data', 36);
  data.writeUInt32LE(samples.length * 2, 40);
  samples.forEach((value, index) => {
    const fadeOut = Math.min((samples.length - index) / (RATE * 0.01), 1);
    data.writeInt16LE(Math.round((value / loudest) * peak * fadeOut * 32767), 44 + index * 2);
  });
  writeFileSync(new URL(name, FOLDER), data);
}

mkdirSync(FOLDER, { recursive: true });

/** A base de feltro da peça pousando na madeira: grave e abafado. */
const LANDING = [
  [196, 1, 0.11],
  [431, 0.7, 0.07],
  [887, 0.4, 0.04],
  [1540, 0.18, 0.022],
];
const move = new Float64Array(Math.round(RATE * 0.16));
knock(move, 0, 1, LANDING, { level: 0.9, length: 0.012, brightness: 0.35 });
save('move.wav', move, 0.6);

/** Na captura, as duas peças se tocam antes: um estalo mais agudo e, logo depois, o pouso. */
const TOUCH = [
  [742, 0.8, 0.045],
  [1380, 0.7, 0.03],
  [2510, 0.45, 0.018],
];
const capture = new Float64Array(Math.round(RATE * 0.22));
knock(capture, 0, 0.9, TOUCH, { level: 1.1, length: 0.008, brightness: 0.6 });
knock(capture, 0.055, 1, LANDING, { level: 0.9, length: 0.012, brightness: 0.35 });
save('capture.wav', capture, 0.75);
