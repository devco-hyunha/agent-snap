import type { MonitorMode } from "../types/settings.types.ts";

// 서비스 슬라이스 타입 정본.
export interface StartupStatusInfo {
  readonly ok: boolean;
  readonly error: string;
  readonly config_dir: string;
  readonly https: boolean;
}

export interface ServerSettingsPayload {
  queue_depth: number;
  language?: string;
  enable_symbol_tools?: boolean;
  enable_web_tools?: boolean;
  enable_execute_tool?: boolean;
  monitor_mode?: MonitorMode;
  prevent_sleep?: boolean;
  sleep_prevent_supported?: boolean;
}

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
  readonly turn_index?: number;
}

export interface CheckpointDiffResponse {
  readonly index: number;
  readonly diff: string;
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

export interface ApprovalPatternsResponse {
  readonly patterns: readonly string[];
}

export interface CommandsApiResponse {
  readonly commands: readonly {
    readonly command: string;
    readonly description: string;
    readonly content: string;
    readonly source: "project" | "user";
  }[];
}

export interface FileWriteResult {
  readonly path: string;
  readonly mtime_ms: number;
}

export interface FileSearchMatchItem {
  readonly path: string;
  readonly line: number;
  readonly text: string;
}

export interface FileSearchResult {
  readonly matches: readonly FileSearchMatchItem[];
  readonly truncated: boolean;
}

export interface SettingsModelItem {
  readonly name: string;
  readonly id: string;
  readonly context_window: number;
}

export interface SettingsEndpointItem {
  readonly name: string;
  readonly kind: string;
  readonly base_url: string;
  readonly has_key: boolean;
  readonly key_masked?: string;
  readonly models: readonly SettingsModelItem[];
}

export interface RuleFileItem {
  readonly path: string;
  readonly content: string;
}