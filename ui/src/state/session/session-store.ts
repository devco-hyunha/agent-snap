// 세션 목록 상태. 목록·이름 메타데이터 조회와 새 세션 생성만 맡음.
import { createSignal } from "solid-js";
import { authHeaders, resolveRequestUrl } from "../../services/auth.ts";
import { getJson } from "../../services/http.ts";
import { getLocale } from "../../constants/locale/index.ts";
import { SESSION_LIST_URL } from "../../constants/session.constants.ts";
import type { SessionRunStatus, SessionStore, SessionSummaryItem } from "./types.ts";

/** 세션 요약 목록에서 식별자→이름 사전을 만듦. */
export const buildSessionNameMap = (
  items: readonly SessionSummaryItem[] | undefined,
): Record<string, string> => {
  const map: Record<string, string> = {};
  if (!items) return map;
  for (const item of items) {
    if (item.name && item.name.trim().length > 0) {
      map[item.id] = item.name.trim();
    }
  }
  return map;
};

/** 세션 요약 목록에서 식별자→상태 사전을 만듦. */
export const buildSessionStatusMap = (
  items: readonly SessionSummaryItem[] | undefined,
): Record<string, SessionRunStatus> => {
  const map: Record<string, SessionRunStatus> = {};
  if (!items) return map;
  for (const item of items) {
    if (item.status) map[item.id] = item.status;
  }
  return map;
};

/** 세션 표시 이름. 지정된 이름(또는 자동 제목)이 있으면 쓰고, 없으면 "새 대화"를 반환. */
export const sessionLabelOf = (
  id: string,
  names: Record<string, string>,
  fallback?: string,
): string => names[id] || fallback || getLocale().SESSION_UNTITLED;

/** 세션 목록 store를 생성함. 조회·생성 동작은 생성한 인스턴스 안에서만 공유됨. */
export const createSessionStore = (): SessionStore => {
  const [sessions, setSessions] = createSignal<string[]>([]);
  const [sessionNames, setSessionNames] = createSignal<Record<string, string>>({});
  const [sessionStatuses, setSessionStatuses] = createSignal<Record<string, SessionRunStatus>>({});
  const [loading, setLoading] = createSignal(true);

  const refresh = async (): Promise<void> => {
    setLoading(true);
    try {
      const data = await getJson<{ session_ids: string[]; sessions?: SessionSummaryItem[] }>(
        SESSION_LIST_URL,
      );
      setSessions(data.session_ids ?? []);
      setSessionNames(buildSessionNameMap(data.sessions));
      setSessionStatuses(buildSessionStatusMap(data.sessions));
    } catch {
      setSessions([]);
      setSessionNames({});
      setSessionStatuses({});
    } finally {
      setLoading(false);
    }
  };

  const create = async (): Promise<string> => {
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

  return {
    sessions,
    sessionNames,
    sessionStatuses,
    loading,
    labelOf: (id: string) => sessionLabelOf(id, sessionNames()),
    statusOf: (id: string) => sessionStatuses()[id] ?? "idle",
    refresh,
    create,
  };
};

/** 앱 전체가 공유하는 세션 목록 단일 인스턴스. */
const sessionStore = createSessionStore();

/** 세션 목록 조회 함수. 앱 조립 뷰가 마운트 시점에 한 번 명시적으로 부름. */
export const refreshSessions = sessionStore.refresh;

/** 새 세션을 만들고 서버가 준 식별자를 목록 맨 앞에 넣음. */
export const createSession = sessionStore.create;

export const useSessions = (): SessionStore => sessionStore;