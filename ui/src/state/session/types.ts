// 세션 슬라이스 타입 정본.
export interface SessionSummaryItem {
  readonly id: string;
  readonly name?: string | null;
}

export interface SessionStore {
  readonly sessions: () => string[];
  readonly sessionNames: () => Record<string, string>;
  readonly loading: () => boolean;
  labelOf: (id: string) => string;
  refresh: () => Promise<void>;
  create: () => Promise<string>;
}