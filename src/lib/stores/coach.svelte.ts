// Estado do Coach: o capítulo aberto, o passo da aula e os desvios da pessoa.
import * as api from '../api';
import type { Color, CommandError, Judgement, Lesson, LessonStep, OpeningSummary, StudyView } from '../api';
import { toCommandError } from '../errors';
import { analysis } from './analysis.svelte';
import { guided, type Part } from './guided.svelte';
import { preview } from './preview.svelte';

/** Lances que a pessoa quis ver ou jogar, saindo do passo atual da aula. */
interface Branch {
  /** Todos os lances desde o início da partida, em UCI. */
  line: string[];
  /** Quantos deles estão no tabuleiro. */
  index: number;
  view: StudyView;
  /** Opinião do Stockfish, para lances sem explicação escrita. */
  judgement: Judgement | null;
  /** Foi a resposta a uma pergunta do coach. */
  answer: boolean;
}

const uciOf = (view: StudyView): string[] => view.moves.map((move) => move.uci);

/** Em segundos, como o banco guarda as datas. */
const startOfToday = () => Math.floor(new Date().setHours(0, 0, 0, 0) / 1000);

class CoachStore {
  openings = $state.raw<OpeningSummary[]>([]);
  side = $state<Color>('black');
  /** A aba aberta na tela de Aberturas. */
  mode = $state<'coach' | 'trainer' | 'progress'>('coach');
  lesson = $state.raw<Lesson | null>(null);
  step = $state(0);
  branch = $state.raw<Branch | null>(null);
  flipped = $state(false);
  thinking = $state(false);
  /** O Stockfish está ocupado com a análise de uma partida. */
  engineBusy = $state(false);
  /** A pessoa acabou de acertar a pergunta. */
  solved = $state(false);
  error = $state.raw<CommandError | null>(null);
  promotion = $state.raw<{ from: string; to: string } | null>(null);
  /** Aumenta quando o tabuleiro precisa desfazer um movimento recusado. */
  boardRevision = $state(0);

  current = $derived<LessonStep | null>(this.lesson?.steps[this.step] ?? null);
  view = $derived<StudyView | null>(this.branch?.view ?? this.current?.view ?? null);
  /** Fora da linha principal, por um desvio da aula ou da própria pessoa. */
  isAside = $derived(this.branch !== null || this.current?.kind === 'detour');
  atStart = $derived(this.step === 0 && !this.branch);
  /** Um desvio nunca é o fim: quando ele acaba, "próximo" volta para a linha principal. */
  atEnd = $derived(!this.branch && this.step === (this.lesson?.steps.length ?? 1) - 1);

  /** Identifica o pedido mais recente; respostas de pedidos antigos são ignoradas. */
  #request = 0;

  async load(): Promise<void> {
    if (this.openings.length > 0) return;
    try {
      this.openings = await api.listOpenings();
    } catch (thrown) {
      this.error = toCommandError(thrown);
    }
  }

  /** `part` é por onde começar, nas aulas guiadas. */
  async open(opening: string, chapter: string, part?: Part): Promise<void> {
    this.#leave();
    guided.leave();
    const request = this.#request;
    try {
      const lesson = await api.openLesson(opening, this.side, chapter);
      if (request !== this.#request) return;
      // A revisão é um extra: se ela falhar, a aula abre do mesmo jeito.
      const warmUp = lesson.guided && !part ? await api.getWarmUp(opening, lesson.side, startOfToday()).catch(() => []) : [];
      if (request !== this.#request) return;
      this.lesson = lesson;
      this.step = 0;
      this.flipped = lesson.side === 'black';
      if (lesson.guided) guided.begin(lesson, part, warmUp);
    } catch (thrown) {
      if (request === this.#request) this.error = toCommandError(thrown);
    }
  }

  close(): void {
    this.#leave();
    guided.leave();
    this.lesson = null;
  }

  nextChapter = $derived.by(() => {
    const lesson = this.lesson;
    const chapters = lesson && this.openings.find((opening) => opening.id === lesson.opening)?.[lesson.side];
    if (!chapters) return null;
    return chapters[chapters.findIndex((chapter) => chapter.id === lesson.chapter) + 1] ?? null;
  });

  // ---------- Navegação ----------

  goTo(step: number): void {
    if (!this.lesson) return;
    this.#leave();
    const last = this.lesson.steps.length - 1;
    // Só conta como vista a aula que chegou ao fim passo a passo, sem pular.
    if (step === last && this.step === last - 1) void this.#finish(this.lesson);
    this.step = Math.max(0, Math.min(step, last));
  }

  async #finish(lesson: Lesson): Promise<void> {
    try {
      await api.finishLesson(lesson.opening, lesson.side, lesson.chapter);
    } catch (thrown) {
      if (lesson === this.lesson) this.error = toCommandError(thrown);
    }
  }

  next(): void {
    const branch = this.branch;
    if (!branch) return this.goTo(this.step + 1);
    const following = branch.view.next[0]?.move.uci;
    if (branch.index < branch.line.length) void this.#showBranch(branch.line, branch.index + 1);
    else if (following) void this.#showBranch([...branch.line, following], branch.index + 1);
    else this.toMainLine();
  }

  previous(): void {
    const branch = this.branch;
    if (!branch) return this.goTo(this.step - 1);
    if (branch.index - 1 <= this.#sharedWithStep(branch.line)) this.toMainLine();
    else void this.#showBranch(branch.line, branch.index - 1);
  }

  /** Sai do desvio: o da pessoa volta ao passo em que ela estava; o da aula, ao fim dele. */
  toMainLine(): void {
    if (this.branch || this.current?.kind !== 'detour') return this.goTo(this.step);
    const steps = this.lesson?.steps ?? [];
    this.goTo(steps.findIndex((step, index) => index > this.step && step.kind === 'back'));
  }

  /** Vai ao lance `count` da linha mostrada, na aula ou no desvio. */
  goToMove(count: number): void {
    const branch = this.branch;
    if (branch && count > this.#sharedWithStep(branch.line)) return void this.#showBranch(branch.line, count);
    const steps = this.lesson?.steps ?? [];
    const wanted = this.view ? uciOf(this.view).slice(0, count).join() : '';
    // O mais perto do passo atual: a mesma posição pode aparecer antes e depois de um desvio.
    let found = -1;
    steps.forEach((step, index) => {
      const shows = step.kind !== 'ask' && uciOf(step.view).join() === wanted;
      if (shows && index <= this.step) found = index;
    });
    if (found >= 0) this.goTo(found);
  }

  /** Quantos lances o desvio tem em comum com o passo da aula. */
  #sharedWithStep(line: string[]): number {
    const main = this.current ? uciOf(this.current.view) : [];
    const different = main.findIndex((uci, index) => line[index] !== uci);
    return different < 0 ? main.length : different;
  }

  /** Desfaz o que vale só para o que está na tela e descarta respostas atrasadas. */
  #leave(): void {
    this.#request++;
    // O motor não precisa terminar uma posição que ninguém está vendo.
    if (this.thinking) void api.cancelAnalysis().catch((error: unknown) => console.error(error));
    this.branch = null;
    this.thinking = false;
    this.engineBusy = false;
    this.solved = false;
    this.promotion = null;
    preview.clear();
    this.error = null;
  }

  // ---------- Desvios da pessoa ----------

  /** Mostra um lance citado no texto. O caminho começa antes do lance comentado. */
  showMention(path: string[]): void {
    if (!this.view) return;
    const line = [...uciOf(this.view).slice(0, -1), ...path];
    void this.#showBranch(line, line.length);
  }

  /** Mostra outro lance no lugar do último. */
  showInstead(uci: string): void {
    this.showMention([uci]);
  }

  showNext(uci: string): void {
    if (!this.view) return;
    const line = [...uciOf(this.view), uci];
    void this.#showBranch(line, line.length);
  }

  /** Chamado quando a pessoa move uma peça no tabuleiro. */
  async movePiece(from: string, to: string, promotion: string | null = null): Promise<void> {
    const view = this.view;
    if (!view) return;
    this.promotion = null;
    const moves = uciOf(view);
    try {
      const tried = await api.tryMove(null, moves, from, to, promotion);
      // A pessoa pode ter navegado enquanto o Rust respondia.
      if (view !== this.view) return;
      if (tried.kind === 'played') return this.#play(moves, tried.uci);
      if (tried.kind === 'promotion_needed') this.promotion = { from, to };
    } catch (thrown) {
      this.error = toCommandError(thrown);
    }
    this.boardRevision++;
  }

  cancelPromotion(): void {
    this.promotion = null;
  }

  #play(before: string[], uci: string): void {
    const line = [...before, uci];
    if (!this.branch) {
      const current = this.current;
      const following = this.lesson?.steps[this.step + 1];
      const isAnswer = current?.kind === 'ask' && current.answer === uci;
      // Jogar o próximo lance da aula apenas avança nela.
      if (isAnswer || (current?.kind !== 'ask' && following && uciOf(following.view).join() === line.join())) {
        this.goTo(this.step + 1);
        this.solved = isAnswer;
        return;
      }
      void this.#showBranch(line, line.length, current?.kind === 'ask');
      return;
    }
    void this.#showBranch(line, line.length);
  }

  async #showBranch(line: string[], index: number, answer = false): Promise<void> {
    const lesson = this.lesson;
    if (!lesson) return;
    const step = this.step;
    const previous = this.branch;
    this.#leave();
    // Até a resposta chegar, continua na tela o que já estava.
    this.branch = previous;
    const request = this.#request;
    const shown = line.slice(0, index);
    try {
      // Os desvios da aula têm textos próprios, que só existem nos passos dela.
      const taught = lesson.steps.find((step) => step.view.comment && uciOf(step.view).join() === shown.join());
      const view = taught?.view ?? (await api.studyPosition(lesson.opening, lesson.side, shown));
      if (request !== this.#request || step !== this.step) return;
      this.branch = { line, index, view, answer, judgement: null };
      if (!view.comment) await this.#judge(shown, request);
    } catch (thrown) {
      const error = toCommandError(thrown);
      if (request !== this.#request) return;
      if (error.code !== 'cancelled') this.error = error;
      this.boardRevision++;
    }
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
      if (request !== this.#request || !this.branch) return;
      const { view } = this.branch;
      const position = { ...view.position, evaluation: view.position.evaluation ?? judgement.evaluation };
      this.branch = { ...this.branch, judgement, view: { ...view, position } };
    } finally {
      if (request === this.#request) this.thinking = false;
    }
  }
}

export const coach = new CoachStore();
