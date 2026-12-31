// Fabrica os sons do app: `node scripts/sons.mjs`.
//
// Uma batida na madeira é a soma de poucas vibrações que somem depressa, cada
// uma no seu tom, mais um estalo muito curto no momento do contato. Os números
// abaixo são só desses tons; nada foi gravado nem copiado de outro programa.
//
// As notas imitam a marimba, que também é madeira, e a kalimba, mais macia. O autor
// escolheu cada uma de ouvido, entre duas ou três opções.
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

/** `partials`: [múltiplo da nota, volume, duração em relação à da nota]. */
function instrument(partials, attack, touch) {
  return (samples, start, frequency, volume, decay) => {
    const noise = noiseSource(19);
    let smooth = 0;
    for (let index = Math.round(start * RATE); index < samples.length; index++) {
      const time = index / RATE - start;
      let value = 0;
      for (const [multiple, level, share] of partials) {
        value += level * Math.sin(2 * Math.PI * frequency * multiple * time) * Math.exp(-time / ((decay * share) / 4));
      }
      smooth += (noise() - smooth) * 0.25;
      value += touch * smooth * Math.exp(-time / 0.003);
      samples[index] += value * volume * Math.min(time / attack, 1);
    }
  };
}

/** Barra de madeira: o segundo tom é quatro vezes mais agudo e some logo. */
const marimba = instrument([[1, 1, 1], [3.98, 0.22, 0.3], [9.9, 0.05, 0.12]], 0.002, 0.35);
/** Lâmina de metal numa caixa de madeira: mais redonda, sem ataque. */
const kalimba = instrument([[1, 1, 1], [2, 0.28, 0.6], [5.4, 0.06, 0.15]], 0.006, 0.12);

const silence = (seconds) => new Float64Array(Math.round(RATE * seconds));

/** Ajusta o volume e grava em WAV mono de 16 bits. `ending`: quanto dura o sumiço final. */
function save(name, samples, peak, ending = 0.01) {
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
    const fadeOut = Math.min((samples.length - index) / (RATE * ending), 1);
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

// Daqui para baixo, o volume final de cada som foi medido com o peso A, que imita o
// ouvido, para nenhum assustar perto do som de lance. Por isso os picos quebrados.

const FELT = { level: 0.9, length: 0.012, brightness: 0.35 };
const tuned = (tune) => LANDING.map(([frequency, level, decay]) => [frequency * tune, level, decay]);
const [A3, E4, G4, C5, E5, G5, A5, C6] = [220, 329.63, 392, 523.25, 659.26, 783.99, 880, 1046.5];
const SOFT_END = 0.03;

/** O roque move duas peças: o rei e, logo depois, a torre. */
const castle = silence(0.29);
knock(castle, 0, 0.34, LANDING, FELT);
knock(castle, 0.11, 0.32, tuned(1.06), FELT);
save('castle.wav', castle, 0.734, SOFT_END);

const promote = silence(0.3);
knock(promote, 0, 0.8, LANDING, FELT);
kalimba(promote, 0.06, G5, 0.25, 0.14);
kalimba(promote, 0.12, C6, 0.27, 0.18);
save('promote.wav', promote, 0.700, SOFT_END);

const check = silence(0.3);
knock(check, 0, 0.8, LANDING, FELT);
marimba(check, 0.045, A5, 0.36, 0.24);
save('check.wav', check, 0.700, SOFT_END);

const start = silence(0.8);
marimba(start, 0, G4, 0.5, 0.45);
marimba(start, 0.17, C5, 0.5, 0.6);
save('start.wav', start, 0.264, SOFT_END);

const premove = silence(0.06);
knock(premove, 0, 0.5, [[620, 1, 0.03], [1240, 0.5, 0.016]], { level: 0.5, length: 0.005, brightness: 0.5 });
save('premove.wav', premove, 0.186, 0.015);

const lowTime = silence(0.3);
marimba(lowTime, 0, A5, 0.5, 0.11);
marimba(lowTime, 0.12, A5, 0.5, 0.18);
save('low-time.wav', lowTime, 0.323, SOFT_END);

const tick = silence(0.05);
knock(tick, 0, 0.5, [[1150, 1, 0.022], [2300, 0.35, 0.01]], { level: 0.4, length: 0.004, brightness: 0.6 });
save('tick.wav', tick, 0.185, 0.0125);

const win = silence(1.1);
marimba(win, 0, C5, 0.42, 0.4);
marimba(win, 0.15, E5, 0.42, 0.4);
marimba(win, 0.3, G5, 0.48, 0.75);
save('win.wav', win, 0.255, SOFT_END);

const loss = silence(0.95);
marimba(loss, 0, G4, 0.5, 0.45);
marimba(loss, 0.24, E4, 0.5, 0.65);
save('loss.wav', loss, 0.296, SOFT_END);

const draw = silence(0.85);
marimba(draw, 0, E4, 0.5, 0.4);
marimba(draw, 0.22, E4, 0.5, 0.58);
save('draw.wav', draw, 0.327, SOFT_END);

const right = silence(0.3);
marimba(right, 0, G5, 0.5, 0.26);
save('right.wav', right, 0.199, SOFT_END);

const wrong = silence(0.3);
kalimba(wrong, 0, A3, 0.6, 0.26);
save('wrong.wav', wrong, 0.428, SOFT_END);

const finished = silence(0.7);
marimba(finished, 0, E5, 0.4, 0.25);
marimba(finished, 0.11, G5, 0.4, 0.25);
marimba(finished, 0.22, C6, 0.4, 0.45);
save('finished.wav', finished, 0.162, SOFT_END);
