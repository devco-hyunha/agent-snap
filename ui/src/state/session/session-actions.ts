// 세션 이름 변경·아카이브·복원·분기 연동 함수. 서버 정본 라우트만 부르며 뷰는 네트워크를 모른다.
import { authHeaders, resolveRequestUrl } from "../../services/auth.ts";
import type { SessionSummaryItem } from "./types.ts";

const sessionsPath = (id: string): string => `/sessions/${encodeURIComponent(id)}`;

/** 세션 이름을 서버 메타데이터에 기록함. */
export const renameSession = async (id: string, name: string): Promise<void> => {
  const path = sessionsPath(id);
  const url = await resolveRequestUrl(path);
  const res = await fetch(url, {
    method: "PATCH",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify({ name }),
  });
  if (!res.ok) throw new Error(`PATCH ${path} failed: ${res.status}`);
};

/** 세션을 아카이브함. 서버는 기록을 남기고 목록에서 뺌. */
export const archiveSession = async (id: string): Promise<void> => {
  const path = sessionsPath(id);
  const url = await resolveRequestUrl(path);
  const res = await fetch(url, {
    method: "DELETE",
    headers: await authHeaders(),
  });
  if (!res.ok) throw new Error(`DELETE ${path} failed: ${res.status}`);
};

/** 보관된 세션 목록을 조회함. */
export const fetchArchivedSessions = async (): Promise<SessionSummaryItem[]> => {
  const url = await resolveRequestUrl("/sessions/archived");
  const res = await fetch(url, { headers: await authHeaders() });
  if (!res.ok) return [];
  const data = (await res.json()) as { sessions?: SessionSummaryItem[] };
  return data.sessions ?? [];
};

/** 보관된 세션을 활성 목록으로 복원함. */
export const restoreArchivedSession = async (id: string): Promise<void> => {
  const path = `${sessionsPath(id)}/restore`;
  const url = await resolveRequestUrl(path);
  const res = await fetch(url, {
    method: "POST",
    headers: await authHeaders(),
  });
  if (!res.ok) throw new Error(`POST ${path} failed: ${res.status}`);
};

/** 기존 세션을 복제(분기)해 새 세션 ID를 돌려받음. */
export const forkSession = async (id: string, maxTurns?: number): Promise<string> => {
  const path = `${sessionsPath(id)}/fork`;
  const url = await resolveRequestUrl(path);
  const res = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify(maxTurns === undefined ? {} : { max_turns: maxTurns }),
  });
  if (!res.ok) throw new Error(`POST ${path} failed: ${res.status}`);
  const data = (await res.json()) as { session_id: string };
  return data.session_id;
};