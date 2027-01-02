// 영속 승인 패턴 목록 조회·삭제 HTTP 서비스.
import { authHeaders, resolveRequestUrl } from "./auth.ts";
import { getJson } from "./http.ts";
import type { ApprovalPatternsResponse } from "./types.ts";

/** 영속 승인 패턴 목록 조회. */
export const fetchApprovalPatterns = async (): Promise<readonly string[]> => {
  const res = await getJson<ApprovalPatternsResponse>("/approval/patterns");
  return Array.isArray(res.patterns) ? res.patterns : [];
};

/** 지정 인덱스의 영속 승인 패턴 삭제 후 남은 목록 반환. */
export const deleteApprovalPattern = async (index: number): Promise<readonly string[]> => {
  const url = await resolveRequestUrl(`/approval/patterns/${index}`);
  const res = await fetch(url, {
    method: "DELETE",
    headers: await authHeaders(),
  });
  if (!res.ok) throw new Error(`DELETE /approval/patterns/${index} failed: ${res.status}`);
  const data = (await res.json()) as ApprovalPatternsResponse;
  return Array.isArray(data.patterns) ? data.patterns : [];
};
