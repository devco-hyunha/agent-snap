// 세션 저장 이력 조회 서비스. POST /session/{id}/continue로 저장된 턴 목록을 읽는다.
import { authHeaders, resolveRequestUrl } from "./auth.ts";
import type { ContinueResponse, StoredTurnItem } from "./types.ts";

/** 세션에 저장된 과거 턴 목록을 가져온다. 실패 시 빈 목록 반환. */
export const fetchSessionHistory = async (sessionId: string): Promise<StoredTurnItem[]> => {
  if (sessionId.length === 0) return [];
  const url = await resolveRequestUrl(`/session/${encodeURIComponent(sessionId)}/continue`);
  const res = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify({ project: "." }),
  });
  if (!res.ok) return [];
  const data = (await res.json()) as ContinueResponse;
  return Array.isArray(data.turns) ? data.turns : [];
};