// 컨텍스트 토큰 사용량 게이지 타입 정본.
export type ContextLevel = "normal" | "warn" | "critical";

export interface ContextUsage {
  readonly tokens: number;
  readonly window: number;
  readonly percent: number;
  readonly level: ContextLevel;
}
