// 세션 슬라이스 타입 정본.
export type SessionRunStatus = "idle" | "running" | "waiting_approval" | "error";

export interface SessionSummaryItem {
  readonly id: string;
  readonly name?: string | null;
  readonly updated_at?: number | null;
  readonly status?: SessionRunStatus | null;
}

export interface SessionStore {
  readonly sessions: () => string[];
  readonly sessionNames: () => Record<string, string>;
  readonly sessionStatuses: () => Record<string, SessionRunStatus>;
  readonly loading: () => boolean;
  labelOf: (id: string) => string;
  statusOf: (id: string) => SessionRunStatus;
  refresh: () => Promise<void>;
  create: () => Promise<string>;
}