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

export const listHistory = (player: string) => invoke<HistoryEntry[]>('list_history', { player });
export const openFromHistory = (id: number) => invoke<OpenedGame>('open_from_history', { id });
export const deleteFromHistory = (id: number) => invoke<void>('delete_from_history', { id });
