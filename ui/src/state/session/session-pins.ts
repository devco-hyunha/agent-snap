// 세션 상단 고정(핀) 순수 로직 및 로컬 저장.
import { SESSION_PIN_STORAGE_KEY } from "../../constants/session.constants.ts";

/** 저장된 고정 세션 ID 목록을 읽음. */
export const loadPinnedSessions = (): string[] => {
  try {
    const raw = globalThis.localStorage?.getItem(SESSION_PIN_STORAGE_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw) as unknown;
    return Array.isArray(parsed) ? parsed.filter((v): v is string => typeof v === "string") : [];
  } catch {
    return [];
  }
};

/** 고정 세션 목록을 저장함. */
export const savePinnedSessions = (ids: readonly string[]): void => {
  try {
    globalThis.localStorage?.setItem(SESSION_PIN_STORAGE_KEY, JSON.stringify(ids));
  } catch {
    // 저장소 미지원 환경 무시.
  }
};

/** 특정 세션 ID의 고정 여부를 토글한 새 목록을 반환. */
export const togglePinId = (pinned: readonly string[], id: string): string[] =>
  pinned.includes(id) ? pinned.filter((item) => item !== id) : [id, ...pinned];

/** 고정된 세션을 상단에, 나머지를 기존 순서대로 정렬함. */
export const sortSessionsWithPins = (
  sessions: readonly string[],
  pinned: readonly string[],
): string[] => {
  const pinSet = new Set(pinned);
  const top: string[] = [];
  const rest: string[] = [];
  for (const id of sessions) {
    if (pinSet.has(id)) top.push(id);
    else rest.push(id);
  }
  return [...top, ...rest];
};
