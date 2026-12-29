// Estado do Treinador: a pessoa joga a abertura e o adversário responde sorteando.
import * as api from '../api';
import type { Color, CommandError, Judgement, Level, Move, StudyView, TrainingAnswer } from '../api';
import { toCommandError } from '../errors';
import { analysis } from './analysis.svelte';
import { coach } from './coach.svelte';
import { preview } from './preview.svelte';

/** Tempo para ver o próprio lance antes de o adversário responder. */
const REPLY_DELAY = 900;

type Phase = 'mine' | 'theirs' | 'wrong' | 'done';

const uciOf = (view: StudyView): string[] => view.moves.map((move) => move.uci);
const pause = (time: number) => new Promise((resolve) => setTimeout(resolve, time));

class TrainerStore {
  side = $state<Color>('black');
  level = $state<Level>('beginner');
  opening = $state<string | null>(null);
  phase = $state<Phase>('mine');
  /** A posição do treino, sem contar um lance errado. */
  current = $state.raw<StudyView | null>(null);
  /** O último acerto, com a explicação. */
  right = $state.raw<StudyView | null>(null);
  /** O lance errado que está no tabuleiro. */
  attempt = $state.raw<StudyView | null>(null);
  judgement = $state.raw<Judgement | null>(null);
  /** Um lance citado na explicação, visto por curiosidade. */
  peek = $state.raw<StudyView | null>(null);
  /** 0: sem ajuda; 1: a peça marcada; 2: o lance inteiro. */
  hint = $state(0);
  hits = $state(0);
  total = $state(0);
  /** Lances que a pessoa não achou de primeira. */
  missed = $state.raw<Move[]>([]);
  /** A posição de onde a revisão parte, ou `null` num treino completo. */
  reviewing = $state.raw<string[] | null>(null);
  flipped = $state(false);
  thinking = $state(false);
  engineBusy = $state(false);
  error = $state.raw<CommandError | null>(null);
  promotion = $state.raw<{ from: string; to: string } | null>(null);
  boardRevision = $state(0);

  view = $derived(this.peek ?? this.attempt ?? this.current);
  /** O lance que se treina nesta posição. */
  taught = $derived(this.current?.next.find((choice) => choice.mine)?.move ?? null);
  canMove = $derived(this.phase === 'mine' && this.peek === null);

  /** O que será salvo no fim do treino. */
  #answers: TrainingAnswer[] = [];
  /** Errou ou pediu ajuda neste lance: ele não conta como acerto de primeira. */
  #stumbled = false;
  /** Identifica o pedido mais recente; respostas de pedidos antigos são ignoradas. */
  #request = 0;

  /** Com `from`, treina só a partir daquela posição. */
  async start(opening: string, side: Color, from: string[] | null = null): Promise<void> {
    const moves = from ?? coach.openings.find((candidate) => candidate.id === opening)?.start;
    if (!moves) return;
    const request = this.#newRequest();
    this.right = this.attempt = this.peek = null;
    this.hits = this.total = 0;
    this.missed = [];
    this.#answers = [];
    this.reviewing = from;
    this.error = null;
    this.side = side;
    this.flipped = side === 'black';
    await this.#guard(request, async () => {
      const view = await api.studyPosition(opening, side, moves);
      if (request !== this.#request) return;
      this.opening = opening;
      await this.#continueFrom(view, request);
    });
  }

  leave(): void {
    this.#newRequest();
    this.opening = null;
    this.current = this.right = this.attempt = this.peek = null;
  }

  /** Mostra a posição e espera a pessoa, joga pelo adversário ou encerra a linha. */
  async #continueFrom(view: StudyView, request: number): Promise<void> {
    this.current = view;
    this.hint = 0;
    this.#stumbled = false;
    const opening = this.opening;
    const following = view.next[0];
    if (!opening || !following) return this.#finish();
    if (following.mine) {
      this.phase = 'mine';
      return;
    }
    this.phase = 'theirs';
    const moves = uciOf(view);
    const [reply] = await Promise.all([api.trainingReply(opening, this.side, moves, this.level), pause(REPLY_DELAY)]);
    if (request !== this.#request) return;
    if (!reply) return this.#finish();
    const after = await api.studyPosition(opening, this.side, [...moves, reply]);
    if (request === this.#request) await this.#continueFrom(after, request);
  }

  async #finish(): Promise<void> {
    this.phase = 'done';
    const answers = this.#answers;
    if (!this.opening || answers.length === 0) return;
    this.#answers = [];
    await api.saveTraining(this.opening, this.side, this.level, this.reviewing !== null, answers);
  }

  /** Chamado quando a pessoa move uma peça no tabuleiro. */
  async movePiece(from: string, to: string, promotion: string | null = null): Promise<void> {
    const current = this.current;
    const opening = this.opening;
    if (!current || !opening || !this.canMove) return;
    this.promotion = null;
    const request = this.#newRequest();
    await this.#guard(request, async () => {
      const moves = uciOf(current);
      const tried = await api.tryMove(null, moves, from, to, promotion);
      if (request !== this.#request) return;
      if (tried.kind !== 'played') {
        if (tried.kind === 'promotion_needed') this.promotion = { from, to };
        this.boardRevision++;
        return;
      }
      const view = await api.studyPosition(opening, this.side, [...moves, tried.uci]);
      if (request !== this.#request) return;
      if (current.next.some((choice) => choice.move.uci === tried.uci)) {
        this.total++;
        if (!this.#stumbled) this.hits++;
        this.#answers.push({ line: moves, first_try: !this.#stumbled });
        this.right = view;
        await this.#continueFrom(view, request);
        return;
      }
      this.#stumble();
      this.attempt = view;
      this.phase = 'wrong';
      if (!view.comment) await this.#judge([...moves, tried.uci], request);
    });
  }

  cancelPromotion(): void {
    this.promotion = null;
  }

  /** Tira o lance errado do tabuleiro e pergunta de novo. */
  tryAgain(): void {
    this.#newRequest();
    this.attempt = this.peek = null;
    if (this.phase === 'wrong') this.phase = 'mine';
  }

  showHint(): void {
    if (this.phase !== 'mine') return;
    this.#stumble();
    this.hint = Math.min(this.hint + 1, 2);
  }

  /** Mostra um lance citado. O caminho começa antes do lance que o texto comenta. */
  async showMention(commented: StudyView, path: string[]): Promise<void> {
    await this.#look([...uciOf(commented).slice(0, -1), ...path]);
  }

  /** Mostra a posição depois do lance `count` da linha que está na tela. */
  async showMove(count: number): Promise<void> {
    if (this.view) await this.#look(uciOf(this.view).slice(0, count));
  }

  async #look(line: string[]): Promise<void> {
    // Durante a resposta do adversário, o tabuleiro ainda vai mudar.
    if (!this.opening || this.phase === 'theirs') return;
    const request = this.#newRequest();
    await this.#guard(request, async () => {
      const view = await api.studyPosition(this.opening!, this.side, line);
      if (request === this.#request) this.peek = view;
    });
  }

  backFromPeek(): void {
    this.peek = null;
    preview.arrow = null;
  }

  #stumble(): void {
    if (!this.#stumbled && this.taught) this.missed = [...this.missed, this.taught];
    this.#stumbled = true;
  }

  async #judge(moves: string[], request: number): Promise<void> {
    // Um pedido ao motor cancelaria a análise da partida que está em andamento.
    if (analysis.isAnalyzing) {
      this.engineBusy = true;
      return;
    }
    this.thinking = true;
    try {
      const judgement = await api.judgeMove(moves);
      if (request !== this.#request || !this.attempt) return;
      this.judgement = judgement;
      this.attempt = { ...this.attempt, position: { ...this.attempt.position, evaluation: judgement.evaluation } };
    } finally {
      if (request === this.#request) this.thinking = false;
    }
  }

  #newRequest(): number {
    if (this.thinking) void api.cancelAnalysis().catch((error: unknown) => console.error(error));
    this.thinking = false;
    this.engineBusy = false;
    this.judgement = null;
    this.promotion = null;
    preview.arrow = null;
    return ++this.#request;
  }

  async #guard(request: number, action: () => Promise<void>): Promise<void> {
    try {
      await action();
    } catch (thrown) {
      const error = toCommandError(thrown);
      if (request !== this.#request) return;
      if (error.code !== 'cancelled') this.error = error;
      this.boardRevision++;
    }
  }
}

export const trainer = new TrainerStore();
