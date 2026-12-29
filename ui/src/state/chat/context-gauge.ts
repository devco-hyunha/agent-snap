// 대화 행 및 서버 실측 토큰 기준 컨텍스트 사용량·임계 등급 계산.
import { DEFAULT_CONTEXT_WINDOW } from "../../constants/chat.constants.ts";
import type { ChatRow } from "../../types/stream.types.ts";
import type { ContextLevel, ContextUsage } from "./context-gauge.types.ts";

// 문자열 길이 기준 한·영 혼합 대략적 토큰 수 추정
export const estimateTokens = (text: string): number =>
  text.length === 0 ? 0 : Math.ceil(text.length / 3.5);

// 서버 누적 토큰 우선 또는 행 추정치 기준 컨텍스트 비율·경고 등급 계산
export const computeContextUsage = (
  rows: readonly ChatRow[],
  windowTokens = DEFAULT_CONTEXT_WINDOW,
  serverTokens?: number,
): ContextUsage => {
  let estimated = 0;
  for (const row of rows) {
    if (!row.meta?.fromHistory || serverTokens === undefined) {
      estimated += estimateTokens(row.text);
    }
  }
  const tokens = serverTokens !== undefined ? serverTokens + estimated : estimated;
  const safeWindow = Math.max(1, windowTokens);
  const percent = Math.min(100, Math.round((tokens / safeWindow) * 100));
  const level: ContextLevel = percent >= 90 ? "critical" : percent >= 80 ? "warn" : "normal";
  return { tokens, window: safeWindow, percent, level };
};
