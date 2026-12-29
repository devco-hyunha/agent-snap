// 세션 수동 컨텍스트 압축 서비스
import { postJson } from "./http.ts";
import type { CompactResult } from "./types.ts";

export const compactSession = async (sessionId: string): Promise<CompactResult> => {
  const res = await postJson(`/sessions/${encodeURIComponent(sessionId)}/compact`, {});
  return (res ?? { compacted: true, before_turns: 0, after_turns: 0, notices: [] }) as CompactResult;
};
