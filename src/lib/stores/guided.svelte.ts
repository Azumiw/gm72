// Estado da aula guiada: ver a linha uma vez, jogá-la com ajuda e depois sozinho.
import * as api from '../api';
import type { CommandError, Guided, GuidedMistake, Judgement, Lesson, Move, StudyView, TrainingAnswer } from '../api';
import { toCommandError } from '../errors';
import { playAnswer } from '../sounds';
import { analysis } from './analysis.svelte';
import { preview } from './preview.svelte';

/** Tempo para ver um lance antes do próximo. */
const REPLY_DELAY = 800;
/** Ajuda que diz o que mudou, marca a peça e, por último, mostra o lance. */
const HINT_TEXT = 1;
const HINT_PIECE = 2;
const HINT_MOVE = 3;

/** `review` só existe na primeira aula do dia. */
const PARTS = ['review', 'goal', 'watch', 'help', 'alone', 'surprise', 'play'] as const;
export type Part = (typeof PARTS)[number];

/** `theirs`: o tabuleiro está se mexendo sozinho. `because`: acertou o porquê e está lendo a explicação. */
type Phase = 'mine' | 'theirs' | 'wrong' | 'why' | 'because' | 'done';

/** Um lance que não é o da aula. */
interface Attempt {
  /** `other`: bom, mas a aula joga outro. `unknown`: o Stockfish não pôde opinar. */
  kind: 'checking' | 'bad' | 'other' | 'unknown';
  played: Move;
  view: StudyView;
  /** O erro comum que a aula já explica. */
  mistake: GuidedMistake | null;
  judgement: Judgement | null;
}

const uciOf = (view: StudyView): string[] => view.moves.map((move) => move.uci);
const pause = (time: number) => new Promise((resolve) => setTimeout(resolve, time));

class GuidedStore {
  lesson = $state.raw<Lesson | null>(null);
  part = $state<Part>('goal');
  phase = $state<Phase>('done');
  /** Quantos lances da linha estão no tabuleiro. */
  index = $state(0);
  hint = $state(0);
  /** O último lance da pessoa foi o certo. */
  right = $state(false);
  attempt = $state.raw<Attempt | null>(null);
  /** Uma posição vista por curiosidade, fora da aula. */
  peek = $state.raw<StudyView | null>(null);
  /** Quantas vezes, em "Com ajuda", foi preciso mostrar o lance. */
  revealed = $state(0);
  /** Opções erradas já escolhidas na pergunta do porquê. */
  rejected = $state.raw<number[]>([]);
  /** Lances em que a pessoa errou ou pediu ajuda jogando sozinha. */
  missed = $state.raw<number[]>([]);
  /** Quantos dos perdidos vão para "Para rever": antes da abertura definida, não há o que treinar. */
  toReview = $derived(this.missed.filter((index) => index >= (this.lesson?.start_ply ?? 0)).length);
  /** Qual dos lances perdidos está sendo refeito, ou `null` durante a linha. */
  retrying = $state<number | null>(null);
  surprise = $state(0);
  /** Posições de aulas anteriores, para relembrar antes da aula. */
  warmUps = $state.raw<StudyView[]>([]);
  warmUp = $state(0);
  /** A posição relembrada, depois do lance certo. */
  remembered = $state.raw<StudyView | null>(null);
  /** O último lance novo que a pessoa acertou, nas aulas que não têm "Assistir". */
  learned = $state<number | null>(null);
  flipped = $state(false);
  thinking = $state(false);
  error = $state.raw<CommandError | null>(null);
  promotion = $state.raw<{ from: string; to: string } | null>(null);
  boardRevision = $state(0);

  guided = $derived<Guided | null>(this.lesson?.guided ?? null);
  parts = $derived(
    PARTS.filter((part) => (part !== 'review' || this.warmUps.length > 0) && (part !== 'watch' || this.guided?.watch !== false)),
  );
  /** O primeiro lance a assistir: os anteriores a pessoa já conhece. */
  watchFrom = $derived((this.guided?.new_from ?? 0) + 1);
  /** O lance da linha que está no tabuleiro. */
  shown = $derived(this.guided?.moves[this.index - 1] ?? null);
  currentSurprise = $derived(this.guided?.surprises[this.surprise] ?? null);
  hasMoreSurprises = $derived(this.surprise + 1 < (this.guided?.surprises.length ?? 0));
  /** A posição da aula, sem contar tentativas. */
  base = $derived.by((): StudyView | null => {
    const { guided, currentSurprise } = this;
    if (!guided) return null;
    if (this.part === 'review') return this.remembered ?? this.warmUps[this.warmUp] ?? null;
    if (this.part === 'goal' || this.part === 'play') return guided.moves.at(-1)!.view;
    if (this.part !== 'surprise') return this.shown?.view ?? guided.start;
    if (!currentSurprise) return null;
    return this.phase === 'done' ? currentSurprise.after : this.phase === 'theirs' ? currentSurprise.before : currentSurprise.asked;
  });
  view = $derived(this.peek ?? this.attempt?.view ?? this.base);
  /** O lance que a pessoa precisa achar. */
  expected = $derived.by((): Move | null => {
    if (this.phase !== 'mine' && this.phase !== 'wrong') return null;
    if (this.part === 'review') return this.warmUps[this.warmUp]?.next[0]?.move ?? null;
    const after = this.part === 'surprise' ? this.currentSurprise?.after : this.guided?.moves[this.index]?.view;
    return after?.moves.at(-1) ?? null;
  });
  /** O que o lance anterior mudou. Nos desvios, a própria pergunta já fala disso. */
  hintText = $derived(this.part === 'surprise' || this.part === 'review' ? null : (this.guided?.moves[this.index]?.hint ?? null));
  canMove = $derived(!this.peek && (this.part === 'watch' || this.phase === 'mine'));

  #answers: TrainingAnswer[] = [];
  /** Errou ou pediu ajuda neste lance. */
  #stumbled = false;
  /** Identifica o pedido mais recente; respostas de pedidos antigos são ignoradas. */
  #request = 0;

  begin(lesson: Lesson, part?: Part, warmUps: StudyView[] = []): void {
    this.lesson = lesson;
    this.warmUps = warmUps;
    this.flipped = lesson.side === 'black';
    this.revealed = 0;
    this.goTo(part ?? this.parts[0]!);
  }

  leave(): void {
    this.#newRequest();
    this.lesson = null;
  }

  goTo(part: Part): void {
    const request = this.#newRequest();
    this.part = part;
    this.index = 0;
    this.phase = 'done';
    this.right = false;
    this.missed = this.rejected = [];
    this.retrying = null;
    this.surprise = this.warmUp = 0;
    this.remembered = this.learned = null;
    this.hint = 0;
    this.#stumbled = false;
    this.#answers = [];
    // Antes do primeiro lance não há nada para ler.
    if (part === 'watch') this.index = this.watchFrom;
    if (part === 'review') this.phase = 'mine';
    if (part === 'help') this.revealed = 0;
    if (part === 'help' || part === 'alone') void this.#guard(request, () => this.#advance(request));
    if (part === 'surprise') void this.#showSurprise(request);
  }

  // ---------- Assistir ----------

  watchNext(): void {
    const total = this.guided?.moves.length ?? 0;
    if (this.part !== 'watch') return;
    this.#newRequest();
    this.index = Math.min(this.index + 1, total);
  }

  watchPrevious(): void {
    if (this.part !== 'watch') return;
    this.#newRequest();
    this.index = Math.max(this.index - 1, this.watchFrom);
  }

  // ---------- Jogar a linha ----------

  /** Joga pelo adversário até ser a vez da pessoa ou a linha acabar. */
  async #advance(request: number): Promise<void> {
    const { guided } = this;
    if (!guided) return;
    this.hint = 0;
    this.#stumbled = false;
    while (this.index < guided.moves.length && !guided.moves[this.index]!.mine) {
      this.phase = 'theirs';
      await pause(REPLY_DELAY);
      if (request !== this.#request) return;
      this.index++;
    }
    if (this.index < guided.moves.length) this.phase = 'mine';
    else await this.#finishLine(request);
  }

  async #finishLine(request: number): Promise<void> {
    const { lesson } = this;
    if (this.part !== 'alone' || !lesson) {
      this.phase = 'done';
      return;
    }
    const answers = this.#answers;
    this.#answers = [];
    this.phase = this.missed.length > 0 ? 'theirs' : 'done';
    if (this.phase === 'done') playAnswer('finished');
    // Entra em "Para rever", mas não no gráfico: repetir a linha que acabou de
    // ver é mais fácil do que um treino e faria a evolução parecer melhor.
    await api.saveTraining(lesson.opening, lesson.side, 'beginner', true, answers);
    await api.finishLesson(lesson.opening, lesson.side, lesson.chapter);
    if (request === this.#request && this.missed.length > 0) await this.#retry(0, request);
  }

  /** Cada lance perdido volta uma vez, logo depois da linha. */
  async #retry(position: number, request: number): Promise<void> {
    this.phase = 'theirs';
    const index = this.missed[position];
    // Já no último lance refeito, senão o som de acerto e este tocariam seguidos.
    if (index === undefined) playAnswer('finished');
    await pause(REPLY_DELAY);
    if (request !== this.#request) return;
    if (index === undefined) {
      this.retrying = null;
      this.index = this.guided?.moves.length ?? 0;
      this.phase = 'done';
      return;
    }
    this.retrying = position;
    this.right = false;
    this.hint = 0;
    this.index = index;
    this.phase = 'mine';
  }

  async #accept(request: number): Promise<void> {
    this.right = true;
    playAnswer('right');
    if (this.part === 'review') return this.#remember(request);
    if (this.part === 'surprise') {
      this.phase = 'done';
      return;
    }
    const answered = this.index;
    const line = this.base ? uciOf(this.base) : [];
    this.index++;
    const { guided } = this;
    this.learned = this.part === 'help' && guided && !guided.watch && answered >= guided.new_from ? answered : null;
    if (this.retrying !== null) return this.#retry(this.retrying + 1, request);
    if (this.part === 'alone') {
      if (answered >= (this.lesson?.start_ply ?? 0)) this.#answers.push({ line, first_try: !this.#stumbled });
      if (this.#stumbled) this.missed = [...this.missed, answered];
    }
    if (this.part === 'help' && this.guided?.why.ply === answered) {
      this.phase = 'why';
      return;
    }
    await this.#advance(request);
  }

  /** Responde à pergunta do porquê. Errar mostra o motivo e deixa escolher de novo. */
  answerWhy(option: number): void {
    if (this.phase !== 'why' || !this.guided) return;
    if (this.guided.why.options[option]?.reply) {
      if (this.rejected.includes(option)) return;
      this.rejected = [...this.rejected, option];
      playAnswer('wrong', 0);
      return;
    }
    // Espera a pessoa ler: seguir sozinho parecia que o clique não tinha feito nada.
    this.phase = 'because';
    playAnswer('right', 0);
  }

  /** Segue a linha depois da explicação do porquê. */
  resume(): void {
    if (this.phase !== 'because') return;
    this.right = false;
    const request = this.#newRequest();
    void this.#guard(request, () => this.#advance(request));
  }

  showHint(): void {
    if (this.phase !== 'mine' || this.hint === HINT_MOVE) return;
    this.#stumbled = true;
    this.right = false;
    this.hint = this.hint === 0 && !this.hintText ? HINT_PIECE : this.hint + 1;
    if (this.hint === HINT_MOVE && this.part === 'help') this.revealed++;
  }

  // ---------- Relembrar ----------

  /** Mostra o lance certo e passa para a próxima posição, ou para a aula. */
  async #remember(request: number): Promise<void> {
    const { lesson, base, expected } = this;
    if (!lesson || !base || !expected) return;
    const line = uciOf(base);
    this.#answers.push({ line, first_try: !this.#stumbled });
    this.phase = 'theirs';
    this.remembered = await api.studyPosition(lesson.opening, lesson.side, [...line, expected.uci]);
    await pause(REPLY_DELAY);
    if (request !== this.#request) return;
    if (this.warmUp + 1 < this.warmUps.length) {
      this.warmUp++;
      this.remembered = null;
      this.right = this.#stumbled = false;
      this.hint = 0;
      this.phase = 'mine';
      return;
    }
    const answers = this.#answers;
    this.goTo('goal');
    // A aula já pode seguir: se não der para salvar, só aparece o aviso.
    await this.#guard(this.#request, () => api.saveTraining(lesson.opening, lesson.side, 'beginner', true, answers));
  }

  // ---------- Saiu do roteiro ----------

  nextSurprise(): void {
    const request = this.#newRequest();
    this.surprise++;
    void this.#showSurprise(request);
  }

  /** Mostra a posição conhecida e só depois o lance inesperado. */
  async #showSurprise(request: number): Promise<void> {
    this.right = false;
    this.hint = 0;
    this.phase = 'theirs';
    await pause(REPLY_DELAY);
    if (request === this.#request) this.phase = 'mine';
  }

  // ---------- Lances da pessoa ----------

  async movePiece(from: string, to: string, promotion: string | null = null): Promise<void> {
    const { base, lesson } = this;
    if (!base || !lesson || !this.canMove) return;
    this.promotion = null;
    const request = this.#newRequest();
    await this.#guard(request, async () => {
      const line = uciOf(base);
      const tried = await api.tryMove(null, line, from, to, promotion);
      if (request !== this.#request) return;
      if (tried.kind !== 'played') {
        if (tried.kind === 'promotion_needed') this.promotion = { from, to };
        this.boardRevision++;
        return;
      }
      if (this.part === 'watch') {
        const next = this.guided?.moves[this.index]?.view.moves.at(-1)?.uci;
        if (tried.uci === next) return this.watchNext();
        return this.#look([...line, tried.uci], request);
      }
      if (tried.uci === this.expected?.uci) return this.#accept(request);
      const view = await api.studyPosition(lesson.opening, lesson.side, [...line, tried.uci]);
      if (request === this.#request) await this.#consider(view, request);
    });
  }

  /** Diz o que acontece com um lance que não é o da aula. */
  async #consider(view: StudyView, request: number): Promise<void> {
    this.right = false;
    const played = view.moves.at(-1)!;
    this.phase = 'wrong';
    this.attempt = { kind: 'checking', played, view, mistake: null, judgement: null };
    let judgement: Judgement | null = null;
    if (!view.choice) {
      judgement = await this.#judge(uciOf(view), request);
      if (request !== this.#request) return;
    }
    const verdict = view.choice?.verdict ?? judgement?.verdict;
    const bad = verdict !== undefined && verdict !== 'good' && verdict !== 'taught';
    if (bad) {
      this.#stumbled = true;
      // Um lance só impreciso não merece o som de erro.
      if (verdict !== 'inaccuracy') playAnswer('wrong');
      // Errar também traz a ajuda, mas só um pedido mostra o lance inteiro.
      if (this.part === 'help') this.hint = Math.max(this.hint, Math.min(this.hint + 1, HINT_PIECE));
    }
    const mistake =
      this.part !== 'help' && this.part !== 'alone'
        ? null
        : (this.guided?.mistakes.find((known) => known.ply === this.index && known.played === played.uci) ?? null);
    if (mistake && uciOf(mistake.view).length > uciOf(view).length) {
      // O castigo vem depois do erro, para dar tempo de ver os dois lances.
      await pause(REPLY_DELAY);
      if (request !== this.#request) return;
    }
    const position = { ...view.position, evaluation: view.position.evaluation ?? judgement?.evaluation ?? null };
    this.attempt = {
      kind: bad ? 'bad' : verdict ? 'other' : 'unknown',
      played,
      view: mistake?.view ?? { ...view, position },
      mistake,
      judgement,
    };
  }

  /** `null` quando o Stockfish está ocupado: um pedido cancelaria a análise em andamento. */
  async #judge(moves: string[], request: number): Promise<Judgement | null> {
    if (analysis.isAnalyzing) return null;
    this.thinking = true;
    try {
      return await api.judgeMove(moves);
    } catch (thrown) {
      // Sem o Stockfish a aula continua: só não dá para dizer se o lance é bom.
      if (request === this.#request) console.error(toCommandError(thrown));
      return null;
    } finally {
      if (request === this.#request) this.thinking = false;
    }
  }

  tryAgain(): void {
    if (this.phase !== 'wrong') return;
    this.#newRequest();
    this.phase = 'mine';
  }

  cancelPromotion(): void {
    this.promotion = null;
  }

  // ---------- Olhar outra posição ----------

  /** Mostra um lance citado. O caminho começa antes do lance que o texto comenta. */
  async showMention(commented: StudyView, path: string[]): Promise<void> {
    // Mantém a tentativa por baixo, para "voltar" devolver a mesma tela.
    const request = ++this.#request;
    await this.#guard(request, () => this.#look([...uciOf(commented).slice(0, -1), ...path], request));
  }

  async #look(line: string[], request: number): Promise<void> {
    const { lesson } = this;
    if (!lesson) return;
    const view = await api.studyPosition(lesson.opening, lesson.side, line);
    if (request === this.#request) this.peek = view;
  }

  backFromPeek(): void {
    this.peek = null;
    preview.clear();
  }

  #newRequest(): number {
    if (this.thinking) void api.cancelAnalysis().catch((error: unknown) => console.error(error));
    this.thinking = false;
    this.attempt = this.peek = this.promotion = this.error = null;
    preview.clear();
    return ++this.#request;
  }

  async #guard(request: number, action: () => Promise<void>): Promise<void> {
    try {
      await action();
    } catch (thrown) {
      if (request !== this.#request) return;
      this.error = toCommandError(thrown);
      this.boardRevision++;
      // Uma falha ao salvar não pode deixar a aula esperando para sempre.
      if (this.phase === 'theirs') this.phase = 'done';
    }
  }
}

export const guided = new GuidedStore();
export { HINT_MOVE, HINT_PIECE, HINT_TEXT };
