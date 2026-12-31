// Estado da partida contra o Stockfish. Só há uma por vez, e ela fica na aba Jogar.
import * as api from '../api';
import type { Clock, Color, CommandError, PlayChoices, PlayEnd, PlayView, Strength } from '../api';
import { toCommandError } from '../errors';
import { t } from '../i18n/index.svelte';
import { play as playSound, soundBetween } from '../sounds';
import { TimeWarning } from '../timeWarning';
import { analysis } from './analysis.svelte';
import { app } from './app.svelte';
import { clock } from './clock.svelte';
import { preview } from './preview.svelte';

/** Tempo para ver o próprio lance antes de o adversário responder. */
const REPLY_DELAY = 700;
/** O som da peça termina antes de começar o do resultado. */
const RESULT_DELAY = 600;

type Phase = 'setup' | 'mine' | 'theirs' | 'over';

const uciOf = (view: PlayView): string[] => view.moves.map((move) => move.uci);
const pause = (time: number) => new Promise((resolve) => setTimeout(resolve, time));

/** A data de hoje como o PGN a escreve. */
function pgnDate(): string {
  const today = new Date();
  const two = (value: number) => String(value).padStart(2, '0');
  return `${today.getFullYear()}.${two(today.getMonth() + 1)}.${two(today.getDate())}`;
}

class PlayStore {
  /** Os lances de onde a partida começa: os da abertura, ou nenhum. `null` sem partida. */
  start = $state.raw<string[] | null>(null);
  /** Continua uma aula ou um treino, e a saída volta para lá. */
  fromLesson = $state(false);
  /** Uma partida pedida pela aula com outra em andamento: espera a resposta. */
  pending = $state.raw<{ moves: string[]; side: Color; strength: Strength } | null>(null);
  side = $state<Color>('black');
  /** As escolhas para uma partida nova; `clock` é o relógio desta. */
  color = $state<PlayChoices['color']>('random');
  clockChoice = $state.raw<Clock | null>(null);
  clock = $state.raw<Clock | null>(null);
  strength = $state<Strength>('newcomer');
  phase = $state<Phase>('setup');
  current = $state.raw<PlayView | null>(null);
  /** Uma posição anterior, vista por curiosidade. */
  peek = $state.raw<PlayView | null>(null);
  end = $state.raw<PlayEnd | null>(null);
  /** O pedido do lance falhou, e a pessoa pode tentar de novo. */
  waiting = $state(false);
  flipped = $state(false);
  error = $state.raw<CommandError | null>(null);
  promotion = $state.raw<{ from: string; to: string } | null>(null);
  /** Aumenta quando o tabuleiro precisa desfazer um movimento recusado. */
  boardRevision = $state(0);
  /** Aumenta quando outra partida vai para o tabuleiro, que muda sem som de lance. */
  game = $state(0);

  underway = $derived(this.phase === 'mine' || this.phase === 'theirs');
  view = $derived(this.peek ?? this.current);
  canMove = $derived(this.phase === 'mine' && this.peek === null);
  /** Quantos lances sobram ao voltar um da pessoa, ou `null` se ela ainda não jogou. */
  #beforeMine = $derived.by(() => {
    const mine = this.current?.moves.findLastIndex((move) => move.black === (this.side === 'black')) ?? -1;
    return this.start && mine >= this.start.length ? mine : null;
  });
  canTakeBack = $derived(this.underway && !this.clock && this.#beforeMine !== null);
  /** O leitor de PGN recusa uma partida sem lances. */
  canAnalyze = $derived((this.current?.moves.length ?? 0) > 0);

  /** Identifica o pedido mais recente; respostas de pedidos antigos são ignoradas. */
  #request = 0;
  #peekRequest = 0;
  #remembered = false;
  #timeWarning = new TimeWarning();
  /** Cala o som do resultado, que não pode invadir a partida seguinte. */
  #silenceResult = () => {};

  /** Continua uma aula ou um treino: mostra a posição e deixa escolher o nível. */
  async prepare(moves: string[], side: Color, strength?: Strength): Promise<void> {
    this.#remember();
    app.tab = 'play';
    const wanted = { moves, side, strength: strength ?? this.strength };
    if (this.underway) {
      this.pending = wanted;
      return;
    }
    this.strength = wanted.strength;
    this.fromLesson = true;
    await this.#setUp(moves, side);
  }

  /** Começa a partida que a aula pediu, no lugar da que estava em andamento. */
  async replace(): Promise<void> {
    const { pending } = this;
    if (!pending) return;
    this.phase = 'over';
    await this.prepare(pending.moves, pending.side, pending.strength);
  }

  /** Uma partida do tabuleiro inicial. */
  async prepareNew(): Promise<void> {
    this.#remember();
    this.fromLesson = false;
    await this.#setUp([], this.color === 'black' ? 'black' : 'white');
  }

  choose(color: PlayChoices['color']): void {
    this.color = color;
    this.side = color === 'black' ? 'black' : 'white';
    this.flipped = color === 'black';
  }

  /** A última escolha, guardada nas configurações. */
  #remember(): void {
    const saved = app.settings?.settings.play;
    if (this.#remembered || !saved) return;
    this.#remembered = true;
    this.color = saved.color;
    this.strength = saved.strength;
    this.clockChoice = saved.clock;
  }

  async #setUp(moves: string[], side: Color): Promise<void> {
    const request = this.#newRequest();
    this.#silenceResult();
    clock.stop();
    this.clock = null;
    this.start = moves;
    this.side = side;
    this.flipped = side === 'black';
    this.current = this.end = null;
    this.game++;
    this.phase = 'setup';
    await this.#guard(request, async () => {
      const view = await api.playPosition(moves);
      if (request === this.#request) this.current = view;
    });
  }

  /** Começa, ou recomeça da mesma posição. */
  async begin(): Promise<void> {
    const { start } = this;
    if (!start) return;
    // Quem revia um lance antigo sai dele agora, também em silêncio.
    this.game++;
    const request = this.#newRequest();
    this.#silenceResult();
    this.#timeWarning.reset();
    this.end = null;
    this.clock = this.fromLesson ? null : this.clockChoice;
    if (!this.fromLesson) {
      this.side = this.color === 'random' ? (Math.random() < 0.5 ? 'white' : 'black') : this.color;
      this.flipped = this.side === 'black';
    }
    clock.reset((this.clock?.initial ?? 0) * 1000);
    if (this.#remembered) void app.save({ play: { color: this.color, strength: this.strength, clock: this.clockChoice } });
    await this.#guard(request, async () => {
      const view = await api.playPosition(start);
      if (request !== this.#request) return;
      this.game++;
      this.current = view;
      playSound('start');
      await this.#follow(view, request);
    });
  }

  leave(): void {
    this.#newRequest();
    this.#silenceResult();
    clock.stop();
    this.clock = null;
    this.start = this.current = this.end = null;
    this.phase = 'setup';
    if (this.fromLesson) app.tab = 'openings';
    this.fromLesson = false;
  }

  async #show(moves: string[], request: number): Promise<void> {
    const view = await api.playPosition(moves);
    if (request !== this.#request) return;
    const before = this.current;
    this.current = view;
    // Quem toca o som do lance é o tabuleiro. Em outra aba, ou vendo um lance
    // antigo, ele não mostra esta posição, e a partida continua mesmo assim.
    if (before && (app.tab !== 'play' || this.peek)) {
      const sound = soundBetween(before.position.fen, view.position.fen, view.moves.at(-1));
      if (sound) playSound(sound);
    }
    await this.#follow(view, request);
  }

  /** Segue da posição mostrada: é a vez de alguém, ou a partida acabou. */
  async #follow(view: PlayView, request: number): Promise<void> {
    if (view.end) {
      clock.stop();
      this.#finish(view.end, RESULT_DELAY);
    } else if (view.position.turn === this.side) {
      this.phase = 'mine';
      this.#countMine();
    } else {
      this.phase = 'theirs';
      await this.#reply(uciOf(view), request);
    }
  }

  #finish(end: PlayEnd, delay = 0): void {
    this.end = end;
    this.phase = 'over';
    const result = end.winner === null ? 'draw' : end.winner === this.side ? 'win' : 'loss';
    this.#silenceResult = playSound(result, delay);
  }

  async #reply(moves: string[], request: number): Promise<void> {
    const theirs = this.side === 'white' ? 'black' : 'white';
    // O primeiro lance das brancas não gasta tempo.
    const timed = moves.length > 0 ? this.clock : null;
    const think = timed ? await api.thinkTime(moves, clock.left[theirs], timed) : REPLY_DELAY;
    if (request !== this.#request) return;
    // O tempo dele é o imitado: se o PC demorar mais, ninguém paga por isso.
    if (timed) clock.start(theirs, () => void this.#runOut(theirs), { limit: think });
    if (timed && think >= clock.left[theirs]) return;
    const [reply] = await Promise.all([api.opponentMove(moves, this.strength), pause(think)]);
    if (request !== this.#request) return;
    if (timed) {
      clock.stop();
      clock.add(theirs, timed.increment * 1000);
    }
    await this.#show([...moves, reply], request);
  }

  /** Conta o tempo da pessoa, que só começa depois do primeiro lance das brancas. */
  #countMine(): void {
    if (!this.clock || !this.current?.moves.length) return;
    this.#timeWarning.resume(clock.left[this.side]);
    clock.start(this.side, () => void this.#runOut(this.side), { onTick: (left) => this.#timeWarning.hear(left) });
  }

  async #runOut(loser: Color): Promise<void> {
    if (!this.current) return;
    const request = this.#newRequest();
    this.phase = 'over';
    await this.#guard(request, async () => {
      const end = await api.outOfTime(uciOf(this.current!), loser);
      if (request === this.#request) this.#finish(end);
    });
  }

  /** Pede de novo o lance do adversário, depois de um erro. */
  async resume(): Promise<void> {
    const { current } = this;
    if (this.phase !== 'theirs' || !current) return;
    const request = this.#newRequest();
    await this.#guard(request, () => this.#reply(uciOf(current), request));
  }

  /** Chamado quando a pessoa move uma peça no tabuleiro. */
  async movePiece(from: string, to: string, promotion: string | null = null, premoved = false): Promise<void> {
    const { current } = this;
    if (!current || !this.canMove) return;
    const request = this.#newRequest();
    // O tempo para quando a peça é solta; conferir o lance não é culpa da pessoa.
    const timed = clock.stop() !== null;
    await this.#guard(request, async () => {
      const moves = uciOf(current);
      const tried = await api.tryMove(null, moves, from, to, promotion);
      if (request !== this.#request) return;
      if (tried.kind === 'played') {
        if (timed && this.clock) clock.add(this.side, this.clock.increment * 1000);
        return this.#show([...moves, tried.uci], request);
      }
      this.#countMine();
      // Parar para perguntar a peça tiraria a rapidez, que é o motivo do pre-move.
      if (tried.kind === 'promotion_needed' && premoved) return this.movePiece(from, to, 'q');
      if (tried.kind === 'promotion_needed') this.promotion = { from, to };
      this.boardRevision++;
    });
  }

  cancelPromotion(): void {
    this.promotion = null;
  }

  /** Desfaz o último lance da pessoa e a resposta a ele. */
  async takeBack(): Promise<void> {
    const count = this.#beforeMine;
    if (!this.canTakeBack || !this.current || count === null) return;
    const moves = uciOf(this.current).slice(0, count);
    const request = this.#newRequest();
    // Desmarca o pre-move, que contava com o lance desfeito.
    this.boardRevision++;
    await this.#guard(request, () => this.#show(moves, request));
  }

  resign(): void {
    if (!this.underway) return;
    this.#newRequest();
    clock.stop();
    this.#finish({ reason: 'resignation', winner: this.side === 'white' ? 'black' : 'white' });
  }

  /** Mostra a posição depois do lance `count`; 0 é o tabuleiro inicial. */
  async look(count: number): Promise<void> {
    const { current } = this;
    if (!current || count < 0) return;
    if (count >= current.moves.length) return this.backFromPeek();
    // Conta à parte dos outros pedidos: olhar um lance antigo não pode
    // interromper o adversário, que talvez esteja pensando.
    const request = ++this.#peekRequest;
    preview.clear();
    try {
      const view = await api.playPosition(uciOf(current).slice(0, count));
      if (request === this.#peekRequest) this.peek = view;
    } catch (thrown) {
      if (request === this.#peekRequest) this.error = toCommandError(thrown);
    }
  }

  /** Anda `steps` lances a partir da posição mostrada. */
  step(steps: number): void {
    if (this.view) void this.look(Math.max(0, this.view.moves.length + steps));
  }

  backFromPeek(): void {
    this.#peekRequest++;
    this.peek = null;
    preview.clear();
  }

  /** Abre a partida terminada na tela de análise. */
  async analyze(): Promise<void> {
    const { current, end } = this;
    if (!current || !end) return;
    const request = this.#newRequest();
    await this.#guard(request, async () => {
      const opponent = `Stockfish (${t(`play.${this.strength}`)})`;
      const names = this.side === 'white' ? [t('play.you'), opponent] : [opponent, t('play.you')];
      const pgn = await api.gamePgn(uciOf(current), end, this.clock, names[0]!, names[1]!, pgnDate());
      if (request !== this.#request) return;
      await analysis.open({ pgn });
      app.tab = 'game';
    });
  }

  #newRequest(): number {
    this.waiting = false;
    this.promotion = null;
    this.pending = null;
    this.error = null;
    this.backFromPeek();
    return ++this.#request;
  }

  async #guard(request: number, action: () => Promise<void>): Promise<void> {
    try {
      await action();
    } catch (thrown) {
      const error = toCommandError(thrown);
      if (request !== this.#request) return;
      if (error.code !== 'cancelled') this.error = error;
      // Sem isto a partida esperaria para sempre um lance que não vem.
      if (this.phase === 'theirs') {
        this.waiting = true;
        clock.stop();
      } else if (this.phase === 'mine') this.#countMine();
      this.boardRevision++;
    }
  }
}

export const play = new PlayStore();
