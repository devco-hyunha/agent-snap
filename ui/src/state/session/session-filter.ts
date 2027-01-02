// 세션 목록 실시간 검색·상태별 필터 순수 로직.
import type { SessionFilterMode } from "./session-filter.types.ts";

/** 검색어(제목·ID)와 상태 필터에 맞는 세션 ID 목록 반환. */
export const filterSessions = (
  ids: readonly string[],
  query: string,
  mode: SessionFilterMode,
  labelOf: (id: string) => string,
  statusOf: (id: string) => string,
  pinnedIds: readonly string[],
): string[] => {
  const q = query.trim().toLowerCase();
  return ids.filter((id) => {
    if (mode === "pinned" && !pinnedIds.includes(id)) return false;
    if (mode === "running" && statusOf(id) !== "running") return false;
    if (mode === "waiting" && statusOf(id) !== "waiting_approval") return false;
    if (q.length === 0) return true;
    return id.toLowerCase().includes(q) || labelOf(id).toLowerCase().includes(q);
  });
};
