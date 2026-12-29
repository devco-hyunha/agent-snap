// 서비스 슬라이스 타입 정본.
export interface WorkspaceItem {
  readonly name: string;
  readonly root: string;
}

export interface WorkspaceInfo {
  readonly current: WorkspaceItem;
  readonly allowed: WorkspaceItem[];
}

export type CheckpointMode = "both" | "code" | "conversation";

export interface CheckpointRestorePayload {
  readonly restore_code: boolean;
  readonly restore_conversation: boolean;
}

export interface CheckpointRestoreResult {
  readonly code_restored: boolean;
  readonly conversation_restored: boolean;
  readonly restored_prompt: string | null;
}

export interface CheckpointSummaryItem {
  readonly index: number;
  readonly started_at: number;
  readonly prompt_preview: string;
}

export interface CheckpointListResponse {
  readonly session_id: string;
  readonly checkpoints: CheckpointSummaryItem[];
}

export interface ModelChoice {
  readonly name: string;
  readonly id: string;
  readonly endpoint: string;
  readonly context_window: number;
}

export interface ModelsResponse {
  readonly models?: ModelChoice[];
}

export interface StoredTurnItem {
  readonly index: number;
  readonly started_at?: number;
  readonly ended_at?: number;
  readonly input: string;
  readonly output: string;
  readonly prompt_tokens?: number;
  readonly completion_tokens?: number;
}

export interface ContinueResponse {
  readonly turns?: StoredTurnItem[];
  readonly prompt_tokens?: number;
  readonly context_window?: number;
}

export interface CompactResult {
  readonly compacted: boolean;
  readonly before_turns: number;
  readonly after_turns: number;
  readonly notices: string[];
}

export interface DiffCommentItem {
  readonly file: string;
  readonly line: number;
  readonly text: string;
}

export interface SessionHistorySnapshot {
  readonly turns: StoredTurnItem[];
  readonly promptTokens?: number;
  readonly contextWindow?: number;
}