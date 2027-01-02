// 체크포인트 복원 및 턴별 Diff 미리보기 API 클라이언트.
import { authHeaders, resolveRequestUrl } from "./auth.ts";
import { getJson } from "./http.ts";
import type {
  CheckpointDiffResponse,
  CheckpointListResponse,
  CheckpointMode,
  CheckpointRestorePayload,
  CheckpointRestoreResult,
  CheckpointSummaryItem,
} from "./types.ts";

/** 세션의 체크포인트(턴) 타임라인 목록 조회. */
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

/** 지정 체크포인트와 현재 작업 트리 간 unified diff 조회. */
export const fetchCheckpointDiff = async (
  sessionId: string,
  index: number,
): Promise<string> => {
  if (sessionId.length === 0 || index <= 0) return "";
  const res = await getJson<CheckpointDiffResponse>(
    `/sessions/${encodeURIComponent(sessionId)}/checkpoints/${index}/diff`,
  );
  return res.diff ?? "";
};

/** 3모드 선택 값을 서버 2플래그 요청 본문으로 변환. */
export const checkpointPayloadOf = (
  mode: CheckpointMode,
  turnIndex?: number,
): CheckpointRestorePayload => {
  const base: CheckpointRestorePayload = {
    restore_code: mode === "both" || mode === "code",
    restore_conversation: mode === "both" || mode === "conversation",
  };
  return turnIndex !== undefined && turnIndex > 0 ? { ...base, turn_index: turnIndex } : base;
};

/** 체크포인트 복원을 요청하고 결과(복원된 사용자 프롬프트 포함)를 반환. */
export const restoreCheckpoint = async (
  sessionId: string,
  mode: CheckpointMode,
  turnIndex?: number,
): Promise<CheckpointRestoreResult> => {
  const url = await resolveRequestUrl(
    `/sessions/${encodeURIComponent(sessionId)}/checkpoint/restore`,
  );
  const res = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify(checkpointPayloadOf(mode, turnIndex)),
  });
  if (!res.ok) throw new Error(`POST checkpoint/restore failed: ${res.status}`);
  return (await res.json()) as CheckpointRestoreResult;
};
