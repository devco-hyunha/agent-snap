// 컨텍스트 사용량 게이지 props 정본.
import type { ChatRow } from "../../types/stream.types.ts";

export interface ContextGaugeProps {
  readonly rows: readonly ChatRow[];
  readonly isRunning: boolean;
  readonly promptTokens?: number;
  readonly contextWindow?: number;
  readonly onCompact: () => void;
}
