// 체크포인트 2플래그 3모드 복원 서비스(결정 111).
import { authHeaders, resolveRequestUrl } from "./auth.ts";
import type {
  CheckpointMode,
  CheckpointRestorePayload,
  CheckpointRestoreResult,
} from "./types.ts";

/** 3모드 선택 값을 서버 2플래그 요청 본문으로 변환한다. */
export const checkpointPayloadOf = (mode: CheckpointMode): CheckpointRestorePayload => ({
  restore_code: mode === "both" || mode === "code",
  restore_conversation: mode === "both" || mode === "conversation",
});

/** 체크포인트 복원을 요청하고 결과(복원된 사용자 프롬프트 포함)를 반환한다. */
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