// 세션 목록 상태. 목록 조회와 새 세션 생성만 맡고 선택 정본은 레이아웃 store에 둔다.
import { createSignal } from "solid-js";
import { authHeaders, resolveRequestUrl } from "../../services/auth";
import { getJson } from "../../services/http.ts";

const SESSION_LIST_URL = "/sessions";

const [sessions, setSessions] = createSignal<string[]>([]);
const [loading, setLoading] = createSignal(true);

const fetchSessions = async (): Promise<void> => {
  setLoading(true);
  try {
    const data = await getJson<{ session_ids: string[] }>(SESSION_LIST_URL);
    setSessions(data.session_ids ?? []);
  } catch {
    setSessions([]);
  } finally {
    setLoading(false);
  }
};

/** 세션 목록 조회 함수. 앱 조립 뷰가 마운트 시점에 한 번 명시적으로 부른다. */
export const refreshSessions = fetchSessions;

/**
 * 새 세션을 만들고 서버가 준 식별자를 목록 맨 앞에 넣는다.
 *
 * @returns 서버가 만든 세션 식별자
 */
export const createSession = async (): Promise<string> => {
  const url = await resolveRequestUrl(SESSION_LIST_URL);
  const res = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify({}),
  });
  if (!res.ok) throw new Error(`POST ${SESSION_LIST_URL} failed: ${res.status}`);
  const data = (await res.json()) as { session_id: string };
  setSessions((prev) => [data.session_id, ...prev]);
  return data.session_id;
};

export const useSessions = () => ({
  sessions,
  loading,
  refresh: refreshSessions,
  create: createSession,
});