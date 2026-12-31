// Estado do Treinador: a pessoa joga a abertura e o adversário responde sorteando.
import * as api from '../api';
import type { Color, CommandError, Evaluation, Judgement, Level, Move, StudyView, TrainingAnswer, Verdict } from '../api';
import { toCommandError } from '../errors';
import { playAnswer } from '../sounds';
import { analysis } from './analysis.svelte';
import { coach } from './coach.svelte';
import { preview } from './preview.svelte';

/** Tempo para ver o próprio lance antes de o adversário responder. */
const REPLY_DELAY = 900;

type Phase = 'mine' | 'theirs' | 'wrong' | 'done';

/** Um lance para comentar no fim do treino. */
export interface ReviewEntry {
  kind: 'bad' | 'inaccuracy' | 'good' | 'hint';
  /** A posição depois do lance; num pedido de ajuda, a posição em que se pediu. */
  view: StudyView;
  verdict: Verdict | null;
  /** O que a aula ensina ali ou, fora dela, o que o Stockfish prefere. */
  better: Move | null;
  /** `better` vem da aula. */
  fromLesson: boolean;
}

const uciOf = (view: StudyView): string[] => view.moves.map((move) => move.uci);
const pause = (time: number) => new Promise((resolve) => setTimeout(resolve, time));

class TrainerStore {
  side = $state<Color>('black');
  level = $state<Level>('beginner');
  opening = $state<string | null>(null);
  phase = $state<Phase>('mine');
  /** A posição do treino, sem contar um lance errado. */
  current = $state.raw<StudyView | null>(null);
  /** O último lance aceito e o que se achou dele. `taught` é o da aula. */
  accepted = $state.raw<{ view: StudyView; verdict: Verdict } | null>(null);
  /** O lance que está sendo julgado ou que precisa ser refeito. */
  attempt = $state.raw<StudyView | null>(null);
  judgement = $state.raw<Judgement | null>(null);
  /** Um lance citado na explicação, visto por curiosidade. */
  peek = $state.raw<StudyView | null>(null);
  /** 0: sem ajuda; 1: a peça marcada; 2: o lance inteiro. */
  hint = $state(0);
  hits = $state(0);
  total = $state(0);
  /** O que comentar no fim. */
  review = $state.raw<ReviewEntry[]>([]);
  /** Um lance bom, mas de fora do material, levou a partida para fora da aula. */
  outside = $state(false);
  /** Fora do material, o que o Stockfish acha da posição em que a pessoa vai jogar. */
  engineView = $state.raw<Evaluation | null>(null);
  /** O treino acabou antes da hora porque o Stockfish não pôde responder. */
  stopped = $state(false);
  /** A posição de onde a revisão parte, ou `null` num treino completo. */
  reviewing = $state.raw<string[] | null>(null);
  flipped = $state(false);
  thinking = $state(false);
  error = $state.raw<CommandError | null>(null);
  promotion = $state.raw<{ from: string; to: string } | null>(null);
  boardRevision = $state(0);

  view = $derived(this.peek ?? this.attempt ?? this.current);
  /** O lance que se treina nesta posição. */
  taught = $derived(this.current?.next.find((choice) => choice.mine)?.move ?? null);
  /** O lance que a dica mostra. */
  suggested = $derived(this.taught ?? this.engineView?.lines[0]?.moves[0] ?? null);
  evaluation = $derived(this.view?.position.evaluation ?? (this.view === this.current ? this.engineView : null));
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
    this.accepted = this.attempt = this.peek = this.judgement = null;
    this.hits = this.total = 0;
    this.review = [];
    this.outside = this.stopped = false;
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
    this.accepted = this.judgement = null;
    this.current = this.attempt = this.peek = null;
  }

  /** Mostra a posição e espera a pessoa, joga pelo adversário ou encerra a linha. */
  async #continueFrom(view: StudyView, request: number): Promise<void> {
    this.current = view;
    this.engineView = null;
    this.hint = 0;
    this.#stumbled = false;
    const opening = this.opening;
    const following = view.next[0];
    if (!opening || (!following && !this.outside)) return this.#finish();
    if (following ? following.mine : view.position.turn === this.side) {
      // Xeque-mate ou rei afogado: não há o que jogar.
      if (Object.keys(view.position.destinations).length === 0) return this.#finish();
      this.phase = 'mine';
      if (!following) await this.#lookAhead(view, request);
      return;
    }
    this.phase = 'theirs';
    const moves = uciOf(view);
    if (!following && analysis.isAnalyzing) return this.#stop();
    const replying = following
      ? api.trainingReply(opening, this.side, moves, this.level)
      : api.outsideReply(moves, this.level);
    const [reply] = await Promise.all([replying, pause(REPLY_DELAY)]);
    if (request !== this.#request) return;
    if (!reply) return this.#finish();
    const after = await api.studyPosition(opening, this.side, [...moves, reply]);
    if (request === this.#request) await this.#continueFrom(after, request);
  }

  /** Fora do material, pede ao Stockfish o valor da posição e o lance para a dica. */
  async #lookAhead(view: StudyView, request: number): Promise<void> {
    if (analysis.isAnalyzing) return;
    this.thinking = true;
    try {
      const evaluation = await api.evaluateLine(null, uciOf(view));
      if (request === this.#request) this.engineView = evaluation;
    } finally {
      if (request === this.#request) this.thinking = false;
    }
  }

  /** Sem o Stockfish não há adversário fora do material: o treino termina ali. */
  async #stop(): Promise<void> {
    this.stopped = true;
    await this.#finish();
  }

  async #finish(): Promise<void> {
    this.phase = 'done';
    if (!this.stopped) playAnswer('finished');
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
        playAnswer('right');
        this.total++;
        if (!this.#stumbled) this.hits++;
        this.#answers.push({ line: moves, first_try: !this.#stumbled });
        this.accepted = { view, verdict: 'taught' };
        this.outside = false;
        await this.#continueFrom(view, request);
        return;
      }
      this.accepted = null;
      this.judgement = null;
      this.attempt = view;
      this.phase = 'theirs';
      if (!view.choice) {
        // Um pedido ao motor cancelaria a análise da partida que está em andamento.
        if (analysis.isAnalyzing) {
          this.current = view;
          this.attempt = null;
          return this.#stop();
        }
        await this.#judge(uciOf(view), request);
        if (request !== this.#request) return;
      }
      await this.#decide(view, request);
    });
  }

  /** Um lance que não é o da aula: só os que estragam a partida voltam. */
  async #decide(view: StudyView, request: number): Promise<void> {
    const opinion = view.choice ?? this.judgement;
    if (!opinion) return;
    const { verdict, redo } = opinion;
    const good = verdict === 'good';
    // Fora da aula, um lance bom não tem nada para comentar.
    if (!good || this.taught) {
      this.#note({
        kind: good ? 'good' : verdict === 'inaccuracy' ? 'inaccuracy' : 'bad',
        view,
        verdict,
        better: this.taught ?? this.judgement?.better ?? null,
        fromLesson: this.taught !== null,
      });
    }
    if (!good && verdict !== 'inaccuracy') playAnswer('wrong');
    if (redo) {
      this.#stumbled = true;
      this.phase = 'wrong';
      return;
    }
    const first = good && !this.#stumbled;
    this.total++;
    if (first) this.hits++;
    this.#answers.push({ line: uciOf(view).slice(0, -1), first_try: first });
    const evaluation = view.position.evaluation ?? this.judgement?.evaluation ?? null;
    const played = { ...view, position: { ...view.position, evaluation } };
    this.accepted = { view: played, verdict };
    this.outside = true;
    this.attempt = null;
    await this.#continueFrom(played, request);
  }

  #note(entry: ReviewEntry): void {
    const line = uciOf(entry.view).join();
    // Insistir no mesmo erro não o repete na lista.
    if (this.review.some((other) => other.kind === entry.kind && uciOf(other.view).join() === line)) return;
    this.review = [...this.review, entry];
  }

  cancelPromotion(): void {
    this.promotion = null;
  }

  /** Tira o lance errado do tabuleiro e pergunta de novo. */
  tryAgain(): void {
    if (this.phase !== 'wrong') return;
    this.#newRequest();
    this.attempt = this.peek = this.judgement = null;
    this.phase = 'mine';
  }

  showHint(): void {
    if (this.phase !== 'mine' || !this.current || !this.suggested) return;
    this.#stumbled = true;
    this.#note({
      kind: 'hint',
      view: this.current,
      verdict: null,
      better: this.suggested,
      fromLesson: this.taught !== null,
    });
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

  /** Mostra a posição de um lance comentado no fim. */
  showReview(entry: ReviewEntry): void {
    this.#newRequest();
    this.peek = entry.view;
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
    preview.clear();
    // Olhar outra posição interrompe o Stockfish; a dica ainda depende dele.
    const { current } = this;
    if (this.phase !== 'mine' || !current || this.taught || this.engineView) return;
    const request = this.#newRequest();
    void this.#guard(request, () => this.#lookAhead(current, request));
  }

  async #judge(moves: string[], request: number): Promise<void> {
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
    this.promotion = null;
    preview.clear();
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
      // O Stockfish falhou ou foi usado por outra tela no meio da jogada: sem
      // encerrar aqui, o treino esperaria para sempre.
      if (this.phase !== 'theirs') return;
      if (this.attempt) this.current = this.attempt;
      this.attempt = null;
      await this.#stop().catch((failure: unknown) => (this.error = toCommandError(failure)));
    }
  }
}

export const trainer = new TrainerStore();
