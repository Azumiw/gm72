// Estado da tela de análise: a partida aberta, o lance atual e a linha de teste.
import * as api from '../api';
import type { CommandError, Evaluation, Game, GameSummary, Move, Position, Progress, Quality } from '../api';
import { toCommandError } from '../errors';

/** Lances experimentados a partir da posição `base` da partida. */
interface TestLine {
  base: number;
  moves: Move[];
  positions: Position[];
  /** Quantos lances de teste estão no tabuleiro. */
  index: number;
}

class AnalysisStore {
  game = $state.raw<Game | null>(null);
  quality = $state<Quality | null>(null);
  /** O número da partida no histórico, depois de analisada. */
  historyId = $state<number | null>(null);
  ply = $state(0);
  flipped = $state(false);
  progress = $state.raw<Progress | null>(null);
  error = $state.raw<CommandError | null>(null);
  testLine = $state.raw<TestLine | null>(null);
  /** Peão que chegou ao fim e espera a escolha da peça. */
  promotion = $state.raw<{ from: string; to: string } | null>(null);
  /** Lance sob o mouse no painel, mostrado como seta. Vale só para a posição em que foi pedido. */
  preview = $state.raw<{ position: Position; move: Move } | null>(null);
  /** Aumenta quando o tabuleiro precisa desfazer um movimento recusado. */
  boardRevision = $state(0);

  position = $derived<Position | null>(
    this.testLine ? (this.testLine.positions[this.testLine.index] ?? null) : (this.game?.positions[this.ply] ?? null),
  );

  /** O lance que levou à posição atual. */
  lastMove = $derived<Move | null>(
    this.testLine && this.testLine.index > 0
      ? (this.testLine.moves[this.testLine.index - 1] ?? null)
      : (this.game?.moves[this.ply - 1] ?? null),
  );

  isAnalyzing = $derived(this.progress !== null);

  /** Identifica o pedido mais recente; respostas de pedidos antigos são ignoradas. */
  #request = 0;

  /** Cancelamento em andamento. Um trabalho novo espera por ele, senão o
      cancelamento atrasado poderia atingir o trabalho errado. */
  #cancelling: Promise<void> = Promise.resolve();

  /** Termina quando a partida está na tela; a análise continua depois disso. */
  async open(summary: Pick<GameSummary, 'pgn'>): Promise<void> {
    await this.#load(() => api.openGame(summary.pgn));
    // Partida já conhecida abre com a análise salva.
    if (this.game && !this.game.summary) void this.analyze(null);
  }

  async openFromHistory(id: number): Promise<void> {
    await this.#load(() => api.openFromHistory(id));
  }

  async #load(load: () => Promise<api.OpenedGame>): Promise<void> {
    await this.close();
    const request = ++this.#request;
    const opened = await load();
    if (request !== this.#request) return;
    this.#show(opened);
    this.ply = 0;
    // Sempre definido, senão o giro da partida anterior passaria para esta.
    this.flipped = opened.you === 'black';
  }

  #show(opened: api.OpenedGame): void {
    this.game = opened.game;
    this.quality = opened.quality;
    this.historyId = opened.history_id;
    this.error = opened.warning;
  }

  async analyze(quality: Quality | null): Promise<void> {
    if (!this.game || this.isAnalyzing) return;
    this.backToGame();
    const request = ++this.#request;
    this.error = null;
    this.progress = { done: 0, total: this.game.positions.length };
    try {
      await this.#cancelling;
      const opened = await api.analyzeGame(this.game.pgn, quality, (progress) => {
        if (request === this.#request) this.progress = progress;
      });
      if (request === this.#request) this.#show(opened);
    } catch (thrown) {
      const error = toCommandError(thrown);
      if (request === this.#request && error.code !== 'cancelled') this.error = error;
    } finally {
      if (request === this.#request) this.progress = null;
    }
  }

  cancel(): Promise<void> {
    this.#cancelling = api.cancelAnalysis().catch((error: unknown) => console.error(error));
    return this.#cancelling;
  }

  /** Fecha a partida e interrompe o que o motor estiver fazendo. */
  async close(): Promise<void> {
    this.#request++;
    this.game = null;
    this.quality = null;
    this.historyId = null;
    this.testLine = null;
    this.promotion = null;
    this.progress = null;
    this.error = null;
    await this.cancel();
  }

  // ---------- Navegação ----------

  goTo(ply: number): void {
    if (!this.game) return;
    this.backToGame();
    this.ply = Math.max(0, Math.min(ply, this.game.moves.length));
  }

  next(): void {
    if (this.testLine) this.#goToTestMove(this.testLine.index + 1);
    else this.goTo(this.ply + 1);
  }

  previous(): void {
    if (!this.testLine) this.goTo(this.ply - 1);
    else if (this.testLine.index <= 1) this.backToGame();
    else this.#goToTestMove(this.testLine.index - 1);
  }

  first(): void {
    this.goTo(0);
  }

  last(): void {
    if (this.testLine) this.#goToTestMove(this.testLine.moves.length);
    else if (this.game) this.goTo(this.game.moves.length);
  }

  showPreview(move: Move): void {
    if (this.position) this.preview = { position: this.position, move };
  }

  hidePreview(): void {
    this.preview = null;
  }

  // ---------- Linha de teste ----------

  /** Todos os lances desde o início até a posição mostrada, em UCI. */
  #currentMoves(): string[] {
    const played = (this.game?.moves ?? []).slice(0, this.ply).map((move) => move.uci);
    const tested = this.testLine?.moves.slice(0, this.testLine.index).map((move) => move.uci) ?? [];
    return [...played, ...tested];
  }

  /** Chamado quando o usuário move uma peça no tabuleiro. */
  async movePiece(from: string, to: string, promotion: string | null = null): Promise<void> {
    const game = this.game;
    if (!game || this.isAnalyzing) return;
    this.promotion = null;
    const before = this.#currentMoves();
    const position = this.position;
    try {
      const tried = await api.tryMove(game.start_fen, before, from, to, promotion);
      // O usuário pode ter navegado enquanto o Rust respondia.
      if (position !== this.position) return;
      if (tried.kind === 'played') await this.#play(before, tried.uci);
      else {
        if (tried.kind === 'promotion_needed') this.promotion = { from, to };
        this.boardRevision++;
      }
    } catch (thrown) {
      this.error = toCommandError(thrown);
      this.boardRevision++;
    }
  }

  cancelPromotion(): void {
    this.promotion = null;
  }

  async #play(before: string[], uci: string): Promise<void> {
    // Repetir o lance da própria partida apenas avança nela.
    if (!this.testLine && this.game?.moves[this.ply]?.uci === uci) {
      this.next();
      return;
    }
    await this.#showTestLine([...before, uci], before.length + 1 - this.ply);
  }

  /** Mostra uma continuação do motor até o lance `count` dela. */
  async showEngineLine(moves: Move[], count: number): Promise<void> {
    const before = this.#currentMoves();
    const line = [...before, ...moves.map((move) => move.uci)];
    await this.#showTestLine(line, before.length + count - this.ply);
  }

  /** Volta um lance e mostra o que era melhor no lugar dele. */
  async showBetterMove(): Promise<void> {
    const better = this.game?.positions[this.ply - 1]?.evaluation?.lines[0];
    if (!better) return;
    this.goTo(this.ply - 1);
    await this.showEngineLine(better.moves, 1);
  }

  async #showTestLine(allMoves: string[], index: number): Promise<void> {
    const game = this.game;
    if (!game || this.isAnalyzing) return;
    const base = this.ply;
    const request = ++this.#request;
    try {
      const described = await api.describeLine(game.start_fen, allMoves, base);
      if (request !== this.#request) return;
      this.testLine = { base, index, ...described };
      await this.#evaluateTestPosition();
    } catch (thrown) {
      if (request === this.#request) this.error = toCommandError(thrown);
    }
  }

  #goToTestMove(index: number): void {
    const line = this.testLine;
    if (!line || index < 1 || index > line.moves.length) return;
    this.promotion = null;
    this.testLine = { ...line, index };
    void this.#evaluateTestPosition();
  }

  async #evaluateTestPosition(): Promise<void> {
    const line = this.testLine;
    if (!this.game || !line || line.positions[line.index]?.evaluation) return;
    const request = ++this.#request;
    try {
      await this.#cancelling;
      if (request !== this.#request) return;
      const evaluation = await api.evaluateLine(this.game.start_fen, this.#currentMoves());
      if (request === this.#request) this.#storeEvaluation(line.index, evaluation);
    } catch (thrown) {
      const error = toCommandError(thrown);
      if (request === this.#request && error.code !== 'cancelled') this.error = error;
    }
  }

  #storeEvaluation(index: number, evaluation: Evaluation): void {
    if (!this.testLine) return;
    const positions = this.testLine.positions.map((position, i) => (i === index ? { ...position, evaluation } : position));
    this.testLine = { ...this.testLine, positions };
  }

  backToGame(): void {
    this.promotion = null;
    if (!this.testLine) return;
    this.testLine = null;
    this.#request++;
    // O motor não precisa terminar uma posição que ninguém está vendo.
    void this.cancel();
  }
}

export const analysis = new AnalysisStore();
