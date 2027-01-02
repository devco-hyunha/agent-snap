// 체크포인트 복원 API 클라이언트(`restore_code`·`restore_conversation` 조합 지원).
import { authHeaders, resolveRequestUrl } from "./auth.ts";
import { getJson } from "./http.ts";
import type {
  CheckpointListResponse,
  CheckpointMode,
  CheckpointRestorePayload,
  CheckpointRestoreResult,
  CheckpointSummaryItem,
} from "./types.ts";

/** 세션의 체크포인트(턴) 타임라인 목록을 조회함. */
export const fetchCheckpoints = async (sessionId: string): Promise<CheckpointSummaryItem[]> => {
  if (sessionId.length === 0) return [];
  try {
    const res = await getJson<CheckpointListResponse>(
      `/sessions/${encodeURIComponent(sessionId)}/checkpoints`,
    );
    return Array.isArray(res.checkpoints) ? res.checkpoints : [];
  } catch {
    return [];
  }
};

/** 3모드 선택 값을 서버 2플래그 요청 본문으로 변환함. */
export const checkpointPayloadOf = (mode: CheckpointMode): CheckpointRestorePayload => ({
  restore_code: mode === "both" || mode === "code",
  restore_conversation: mode === "both" || mode === "conversation",
});

/** 체크포인트 복원을 요청하고 결과(복원된 사용자 프롬프트 포함)를 반환함. */
export const restoreCheckpoint = async (
  sessionId: string,
  mode: CheckpointMode,
): Promise<CheckpointRestoreResult> => {
  const url = await resolveRequestUrl(
    `/sessions/${encodeURIComponent(sessionId)}/checkpoint/restore`,
  );
  const res = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify(checkpointPayloadOf(mode)),
  });
  if (!res.ok) throw new Error(`POST checkpoint/restore failed: ${res.status}`);
  return (await res.json()) as CheckpointRestoreResult;
};