// 세션 이름 변경·아카이브 연동 함수. 서버 정본 라우트만 부르며 뷰는 네트워크를 모른다.
import { authHeaders, resolveRequestUrl } from "../../services/auth";

const sessionsPath = (id: string): string => `/sessions/${encodeURIComponent(id)}`;

/**
 * 세션 이름을 서버 메타데이터에 기록한다.
 *
 * @param id - 바꿀 세션 식별자
 * @param name - 새 이름
 */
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

/**
 * 세션을 아카이브한다. 서버는 기록을 남기고 목록에서 뺀다.
 *
 * @param id - 아카이브할 세션 식별자
 */
export const archiveSession = async (id: string): Promise<void> => {
  const path = sessionsPath(id);
  const url = await resolveRequestUrl(path);
  const res = await fetch(url, {
    method: "DELETE",
    headers: await authHeaders(),
  });
  if (!res.ok) throw new Error(`DELETE ${path} failed: ${res.status}`);
};