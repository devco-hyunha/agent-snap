// 세션 저장 이력 및 서버 토큰 요약 조회 서비스
import { authHeaders, resolveRequestUrl } from "./auth.ts";
import type { ContinueResponse, SessionHistorySnapshot, StoredTurnItem } from "./types.ts";

// 세션 저장 이력과 서버 누적 토큰 요약 동시 조회
export const fetchSessionSnapshot = async (sessionId: string): Promise<SessionHistorySnapshot> => {
  if (sessionId.length === 0) return { turns: [] };
  const url = await resolveRequestUrl(`/session/${encodeURIComponent(sessionId)}/continue`);
  const res = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify({ project: "." }),
  });
  if (!res.ok) return { turns: [] };
  const data = (await res.json()) as ContinueResponse;
  return {
    turns: Array.isArray(data.turns) ? data.turns : [],
    promptTokens: typeof data.prompt_tokens === "number" ? data.prompt_tokens : undefined,
    contextWindow: typeof data.context_window === "number" ? data.context_window : undefined,
  };
};

// 세션 저장 과거 턴 목록 조회
export const fetchSessionHistory = async (sessionId: string): Promise<StoredTurnItem[]> =>
  (await fetchSessionSnapshot(sessionId)).turns;
