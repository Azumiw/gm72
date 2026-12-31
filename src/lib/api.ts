// Os comandos do Rust e o formato dos dados que eles trocam com a interface.
// Os tipos espelham as estruturas em src-tauri/src; mude os dois lados juntos.
import { Channel, invoke } from '@tauri-apps/api/core';
import type { Language } from './i18n/index.svelte';

export type Color = 'white' | 'black';
export type Quality = 'fast' | 'normal' | 'deep';
export type Piece = 'pawn' | 'knight' | 'bishop' | 'rook' | 'queen' | 'king';
export type MoveClass = 'best' | 'excellent' | 'good' | 'inaccuracy' | 'mistake' | 'blunder';

/** Sempre do ponto de vista das brancas. */
export type Score =
  | { kind: 'cp'; value: number }
  | { kind: 'mate'; value: number }
  | { kind: 'checkmate'; value: { white_wins: boolean } }
  | { kind: 'draw' };

export interface Tags {
  white: string;
  black: string;
  white_elo: string;
  black_elo: string;
  event: string;
  date: string;
  result: string;
}

export interface Move {
  san: string;
  uci: string;
  from: string;
  to: string;
  number: number;
  black: boolean;
  piece: Piece;
  captured: Piece | null;
  promotion: Piece | null;
  castling: 'short' | 'long' | null;
  check: boolean;
  mate: boolean;
  /** Outra peça do mesmo tipo também poderia ir para a mesma casa. */
  ambiguous: boolean;
}

export interface GameMove extends Move {
  class: MoveClass | null;
}

/** Quem está melhor e quanto. */
export interface Situation {
  level: 'balanced' | 'slight' | 'clear' | 'winning' | 'mate' | 'checkmate' | 'draw';
  white: boolean;
}

export interface EngineLine {
  score: Score;
  /** Como esta sugestão se compara com a primeira. */
  comparison:
    | 'only_move'
    | 'best'
    | 'best_defense'
    | 'equal'
    | 'slightly_worse'
    | 'worse'
    | 'slower_mate'
    | 'misses_mate'
    | 'gets_mated';
  moves: Move[];
}

export interface Evaluation {
  score: Score;
  situation: Situation;
  white_win_percent: number;
  depth: number;
  lines: EngineLine[];
}

export interface Position {
  fen: string;
  turn: Color;
  check: boolean;
  destinations: Record<string, string[]>;
  evaluation: Evaluation | null;
}

export interface Accuracies {
  white: number | null;
  black: number | null;
}

export interface Summary {
  game: Accuracies;
  opening: Accuracies;
  opening_end_ply: number;
  opening_end_score: Score;
  white_counts: Record<MoveClass, number>;
  black_counts: Record<MoveClass, number>;
}

export interface Game {
  tags: Tags;
  pgn: string;
  start_fen: string | null;
  /** Uma a mais que `moves`: a primeira é a posição inicial. */
  positions: Position[];
  moves: GameMove[];
  summary: Summary | null;
}

export interface OpenedGame {
  game: Game;
  history_id: number | null;
  quality: Quality | null;
  /** O lado do usuário, se ele é um dos jogadores. */
  you: Color | null;
  warning: CommandError | null;
}

export interface CommandError {
  code: string;
  [detail: string]: unknown;
}

export interface GameSummary {
  tags: Tags;
  move_count: number;
  pgn: string;
  error: CommandError | null;
}

export interface Progress {
  done: number;
  total: number;
}

export interface Settings {
  language: Language | 'auto';
  quality: Quality;
  threads: number | null;
  hash_mb: number | null;
  engine_details: boolean;
  /** De todos os sons: de 0 (mudo) a 10. */
  volume: number;
  /** Começo e fim da partida, pouco tempo, acertos e erros. */
  extra_sounds: boolean;
  /** Marcar o próximo lance enquanto o adversário pensa. */
  premove: boolean;
  /** Se as partidas contra o Stockfish do app entram no resumo dos erros. */
  count_app_games: boolean;
  /** A última escolha na aba Jogar. */
  play: PlayChoices;
  player: Player;
}

export type Site = 'chesscom' | 'lichess';

/** Os nicks do usuário e o que ele já respondeu sobre eles. */
export interface Player {
  chesscom: string;
  lichess: string;
  /** A janela da primeira vez já foi respondida. */
  asked: boolean;
  /** "Não quero usar nick". */
  never: boolean;
  /** Nicks que não são dele. */
  refused: string[];
  /** Sites em que ele apagou o nick. */
  silenced: Site[];
}

export interface NickQuestion {
  site: Site;
  names: string[];
}

export interface SettingsView {
  settings: Settings;
  hardware: {
    recommended_threads: number;
    max_threads: number;
    recommended_hash_mb: number;
    max_hash_mb: number;
  };
  min_hash_mb: number;
  system_language: Language;
}

export interface HistoryEntry {
  id: number;
  white: string;
  black: string;
  event: string;
  date: string;
  result: string;
  white_accuracy: number | null;
  black_accuracy: number | null;
  quality: Quality;
  analyzed_at: number;
}

export type TriedMove = { kind: 'illegal' } | { kind: 'promotion_needed' } | { kind: 'played'; uci: string };

export interface TestLine {
  moves: Move[];
  positions: Position[];
}

// ---------- Aberturas ----------

/** Um texto do material de aberturas, que vem do Rust nos dois idiomas. */
export interface LocalText {
  pt: string;
  en: string;
}

export interface ChapterSummary {
  id: string;
  name: LocalText;
  move_count: number;
  /** Dá para começar jogando a linha sozinho. */
  guided: boolean;
}

export interface OpeningSummary {
  id: string;
  name: LocalText;
  /** Lances que definem a abertura, em UCI. */
  start: string[];
  white: ChapterSummary[];
  black: ChapterSummary[];
}

/** Muda só a frequência das respostas do adversário no Treinador. */
export type Level = 'beginner' | 'intermediate';

export type Verdict = 'taught' | 'trap' | 'good' | 'inaccuracy' | 'mistake' | 'blunder';

export interface Choice {
  move: Move;
  /** É a vez de quem está aprendendo. */
  mine: boolean;
  verdict: Verdict;
  /** Ruim demais para o treino seguir. */
  redo: boolean;
  /** Parte das partidas em que o lance aparece, de 0 a 1. */
  beginners: number;
  club: number;
}

/** Um pedaço de frase: texto comum ou um lance que se pode ver no tabuleiro. */
export type Segment = { kind: 'plain'; text: string } | { kind: 'mention'; move: Move; path: string[] };

export interface CommentText {
  text: Segment[];
  care: Segment[] | null;
  more: Segment[] | null;
}

export interface Comment {
  pt: CommentText;
  en: CommentText;
  arrows: [from: string, to: string][];
  squares: string[];
  principle: 'development' | 'queen_time' | 'king_safety' | 'center' | null;
}

export interface StudyView {
  /** Todos os lances desde o início da partida. */
  moves: Move[];
  position: Position;
  name: LocalText | null;
  /** Explicação do último lance. */
  comment: Comment | null;
  choice: Choice | null;
  /** Os outros lances explicados no lugar do último. */
  instead: Choice[];
  /** Os lances que têm continuação a partir daqui. */
  next: Choice[];
}

export type LessonStep = { view: StudyView } & (
  | { kind: 'intro'; text: LocalText[] }
  | { kind: 'ask'; question: LocalText; answer: string }
  | { kind: 'move' }
  | { kind: 'detour'; entry: Choice; base: number }
  | { kind: 'back' }
  | { kind: 'end'; ideas: LocalText[]; setup: LocalText; plan: LocalText }
);

/** Um erro comum, já com o castigo no tabuleiro. */
export interface GuidedMistake {
  /** O lance da linha que era o certo. */
  ply: number;
  played: string;
  view: StudyView;
  text: LocalText;
  arrows: [from: string, to: string][];
  squares: string[];
}

/** A aula em que a pessoa vê a linha, joga com ajuda e depois sozinha. */
export interface Guided {
  goal: LocalText;
  tasks: { name: LocalText; text: LocalText }[];
  start: StudyView;
  /** `view` é a posição depois do lance; `task`, um índice em `tasks`. */
  moves: { view: StudyView; mine: boolean; say: LocalText; task: number | null; hint: LocalText | null }[];
  mistakes: GuidedMistake[];
  /** A opção sem `reply` é a certa. */
  why: { ply: number; question: LocalText; options: { text: LocalText; reply: LocalText | null }[]; right: LocalText };
  /** Quantos lances a pessoa já conhece da aula principal. */
  new_from: number;
  /** Uma aula quase igual à principal não tem a parte de assistir. */
  watch: boolean;
  surprises: { before: StudyView; asked: StudyView; answer: string; after: StudyView; question: LocalText; result: LocalText }[];
}

export interface Lesson {
  opening: string;
  side: Color;
  chapter: string;
  name: LocalText;
  steps: LessonStep[];
  /** Quando existe, vale no lugar dos passos. */
  guided: Guided | null;
  /** Quantos lances definem a abertura e não são estudados. */
  start_ply: number;
}

/** O que o Stockfish acha de um lance que não está no material. */
export interface Judgement {
  verdict: Verdict;
  /** Ruim demais para o treino seguir. */
  redo: boolean;
  evaluation: Evaluation;
  reply: Move | null;
  better: Move | null;
}

export interface TrainingResult {
  finished_at: number;
  hits: number;
  total: number;
}

export interface OpeningProgress {
  /** Capítulos vistos até o fim. */
  lessons: string[];
  training_count: number;
  /** Os últimos treinos, do mais antigo para o mais novo. */
  trainings: TrainingResult[];
  /** O começo comparado com agora, de 0 a 1. `null` enquanto há poucos treinos. */
  trend: { before: number; now: number; compared: number; direction: 'up' | 'steady' | 'down' } | null;
  missing_to_compare: number;
  /** Posições em que a pessoa ainda erra. */
  review: { line: string[]; move: Move; name: LocalText | null; missed: number; seen: number }[];
}

// ---------- Partida contra o Stockfish ----------

export type Strength = 'newcomer' | 'beginner' | 'intermediate' | 'hard';

/** O ritmo da partida, em segundos. */
export interface Clock {
  initial: number;
  increment: number;
}

export interface PlayChoices {
  color: Color | 'random';
  strength: Strength;
  clock: Clock | null;
}

export interface PlayEnd {
  reason: 'checkmate' | 'stalemate' | 'material' | 'repetition' | 'fifty_moves' | 'resignation' | 'time';
  /** `null` é empate. */
  winner: Color | null;
}

export interface PlayView {
  /** Todos os lances desde o início da partida. */
  moves: Move[];
  position: Position;
  /** Peças capturadas por cada lado, e os pontos das brancas menos os das pretas. */
  material: { by_white: Piece[]; by_black: Piece[]; balance: number };
  end: PlayEnd | null;
}

/** Um lance da pessoa no treino. */
export interface TrainingAnswer {
  /** Lances até a posição em que ela jogou, em UCI. */
  line: string[];
  first_try: boolean;
}

export const getSettings = () => invoke<SettingsView>('get_settings');
export const saveSettings = (settings: Settings) => invoke<SettingsView>('save_settings', { settings });

export const importText = (text: string) => invoke<GameSummary[]>('import_text', { text });
export const importFile = (filterName: string) => invoke<GameSummary[] | null>('import_file', { filterName });

export const openGame = (pgn: string) => invoke<OpenedGame>('open_game', { pgn });
export const cancelAnalysis = () => invoke<void>('cancel_analysis');

export function analyzeGame(
  pgn: string,
  quality: Quality | null,
  onProgress: (progress: Progress) => void,
): Promise<OpenedGame> {
  const channel = new Channel<Progress>();
  channel.onmessage = onProgress;
  return invoke<OpenedGame>('analyze_game', { pgn, quality, onProgress: channel });
}

export const tryMove = (startFen: string | null, moves: string[], from: string, to: string, promotion: string | null) =>
  invoke<TriedMove>('try_move', { startFen, moves, from, to, promotion });
export const describeLine = (startFen: string | null, moves: string[], base: number) =>
  invoke<TestLine>('describe_line', { startFen, moves, base });
export const evaluateLine = (startFen: string | null, moves: string[]) =>
  invoke<Evaluation>('evaluate_line', { startFen, moves });

export type MistakeKind = 'allowed_mate' | 'missed_mate' | 'hung_piece' | 'missed_capture' | 'lost_sequence';

/** Um lance que custou pontos. `ply` é a posição antes dele. */
export interface CostlyMove {
  game: number;
  ply: number;
  kind: MistakeKind;
  opponent: string;
  date: string;
  played: Move;
}

/** O que mais custou pontos ao usuário nas últimas partidas. */
export type MistakesOverview =
  | { state: 'needs_nick' }
  | { state: 'off' }
  | { state: 'nothing_repeated' }
  | { state: 'few_games'; missing: number }
  | { state: 'found'; games: number; kinds: { kind: MistakeKind; games: number }[]; moves: CostlyMove[] };

export const costlyMistakes = () => invoke<MistakesOverview>('costly_mistakes');
export const nickQuestion = (id: number) => invoke<NickQuestion | null>('nick_question', { id });
export const repeatedNicks = () => invoke<Record<Site, string | null>>('repeated_nicks');
export const listHistory = (player: string) => invoke<HistoryEntry[]>('list_history', { player });
export const openFromHistory = (id: number) => invoke<OpenedGame>('open_from_history', { id });
export const deleteFromHistory = (id: number) => invoke<void>('delete_from_history', { id });

export const listOpenings = () => invoke<OpeningSummary[]>('list_openings');
export const openLesson = (opening: string, side: Color, chapter: string) =>
  invoke<Lesson>('open_lesson', { opening, side, chapter });
export const studyPosition = (opening: string, side: Color, moves: string[]) =>
  invoke<StudyView>('study_position', { opening, side, moves });
/** `null` quando a linha acabou. */
export const trainingReply = (opening: string, side: Color, moves: string[], level: Level) =>
  invoke<string | null>('training_reply', { opening, side, moves, level });
/** A resposta do Stockfish fora do material. `null` quando o treino chegou ao fim. */
export const outsideReply = (moves: string[], level: Level) =>
  invoke<string | null>('outside_reply', { moves, level });
export const judgeMove = (moves: string[]) => invoke<Judgement>('judge_move', { moves });

export const playPosition = (moves: string[]) => invoke<PlayView>('play_position', { moves });
export const opponentMove = (moves: string[], strength: Strength) =>
  invoke<string>('opponent_move', { moves, strength });
/** `date` no formato do PGN: 2026.12.30. */
export const thinkTime = (moves: string[], left: number, clock: Clock) =>
  invoke<number>('think_time', { moves, left: Math.round(left), clock });
export const outOfTime = (moves: string[], loser: Color) => invoke<PlayEnd>('out_of_time', { moves, loser });
export const gamePgn = (moves: string[], end: PlayEnd, clock: Clock | null, white: string, black: string, date: string) =>
  invoke<string>('game_pgn', { moves, end, clock, white, black, date });

export const getProgress = (opening: string, side: Color) =>
  invoke<OpeningProgress>('get_progress', { opening, side });
/** Posições de aulas anteriores, na primeira aula do dia. `today` é a meia-noite de hoje, em segundos. */
export const getWarmUp = (opening: string, side: Color, today: number) =>
  invoke<StudyView[]>('get_warm_up', { opening, side, today });
export const finishLesson = (opening: string, side: Color, chapter: string) =>
  invoke<void>('finish_lesson', { opening, side, chapter });
export const saveTraining = (
  opening: string,
  side: Color,
  level: Level,
  review: boolean,
  answers: TrainingAnswer[],
) => invoke<void>('save_training', { opening, side, level, review, answers });
