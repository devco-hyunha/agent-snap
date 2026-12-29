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
  readonly input: string;
  readonly output: string;
}

export interface ContinueResponse {
  readonly turns?: StoredTurnItem[];
}