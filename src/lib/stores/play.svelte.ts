// Estado da partida contra o Stockfish, que continua uma aula ou um treino.
import * as api from '../api';
import type { Color, CommandError, PlayEnd, PlayView, Strength } from '../api';
import { toCommandError } from '../errors';
import { t } from '../i18n/index.svelte';
import { analysis } from './analysis.svelte';
import { app } from './app.svelte';
import { preview } from './preview.svelte';

/** Tempo para ver o próprio lance antes de o adversário responder. */
const REPLY_DELAY = 700;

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
  /** Os lances da abertura, de onde a partida começa. `null` sem partida. */
  start = $state.raw<string[] | null>(null);
  side = $state<Color>('black');
  strength = $state<Strength>('newcomer');
  phase = $state<Phase>('setup');
  current = $state.raw<PlayView | null>(null);
  /** Uma posição anterior, vista por curiosidade. */
  peek = $state.raw<PlayView | null>(null);
  end = $state.raw<PlayEnd | null>(null);
  /** O Stockfish foi usado por outra tela e o lance dele ainda não veio. */
  waiting = $state(false);
  flipped = $state(false);
  error = $state.raw<CommandError | null>(null);
  promotion = $state.raw<{ from: string; to: string } | null>(null);
  /** Aumenta quando o tabuleiro precisa desfazer um movimento recusado. */
  boardRevision = $state(0);

  view = $derived(this.peek ?? this.current);
  canMove = $derived(this.phase === 'mine' && this.peek === null);
  /** Quantos lances sobram ao voltar um da pessoa, ou `null` se ela ainda não jogou. */
  #beforeMine = $derived.by(() => {
    const mine = this.current?.moves.findLastIndex((move) => move.black === (this.side === 'black')) ?? -1;
    return this.start && mine >= this.start.length ? mine : null;
  });
  canTakeBack = $derived((this.phase === 'mine' || this.phase === 'theirs') && this.#beforeMine !== null);

  /** Identifica o pedido mais recente; respostas de pedidos antigos são ignoradas. */
  #request = 0;
  #peekRequest = 0;

  /** Mostra a posição e deixa escolher o nível. */
  async prepare(moves: string[], side: Color): Promise<void> {
    const request = this.#newRequest();
    this.start = moves;
    this.side = side;
    this.flipped = side === 'black';
    this.current = this.end = null;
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
    const request = this.#newRequest();
    this.end = null;
    await this.#guard(request, () => this.#show(start, request));
  }

  leave(): void {
    this.#newRequest();
    this.start = this.current = this.end = null;
    this.phase = 'setup';
  }

  async #show(moves: string[], request: number): Promise<void> {
    const view = await api.playPosition(moves);
    if (request !== this.#request) return;
    this.current = view;
    if (view.end) {
      this.end = view.end;
      this.phase = 'over';
    } else if (view.position.turn === this.side) {
      this.phase = 'mine';
    } else {
      this.phase = 'theirs';
      await this.#reply(moves, request);
    }
  }

  async #reply(moves: string[], request: number): Promise<void> {
    // Um pedido ao motor cancelaria a análise da partida que está em andamento.
    if (analysis.isAnalyzing) {
      this.waiting = true;
      return;
    }
    const [reply] = await Promise.all([api.opponentMove(moves, this.strength), pause(REPLY_DELAY)]);
    if (request === this.#request) await this.#show([...moves, reply], request);
  }

  /** Pede de novo o lance do adversário, quando o Stockfish volta a estar livre. */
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
    await this.#guard(request, async () => {
      const moves = uciOf(current);
      const tried = await api.tryMove(null, moves, from, to, promotion);
      if (request !== this.#request) return;
      if (tried.kind === 'played') return this.#show([...moves, tried.uci], request);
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
    if (this.phase !== 'mine' && this.phase !== 'theirs') return;
    this.#newRequest();
    this.end = { reason: 'resignation', winner: this.side === 'white' ? 'black' : 'white' };
    this.phase = 'over';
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
      const pgn = await api.gamePgn(uciOf(current), end, names[0]!, names[1]!, pgnDate());
      if (request !== this.#request) return;
      await analysis.open({ pgn });
      app.tab = 'game';
    });
  }

  #newRequest(): number {
    if (this.phase === 'theirs' && !this.waiting) void api.cancelAnalysis().catch((error: unknown) => console.error(error));
    this.waiting = false;
    this.promotion = null;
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
      if (this.phase === 'theirs') this.waiting = true;
      this.boardRevision++;
    }
  }
}

export const play = new PlayStore();
