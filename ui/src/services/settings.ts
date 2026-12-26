// 설정 연동 함수. 서버 정본 라우트만 부르며 뷰는 네트워크를 모른다.
import { authHeaders, resolveRequestUrl } from "../services/auth.ts";

const SETTINGS_PATH = "/settings";

/**
 * 적용된 큐 깊이를 서버에서 읽는다.
 *
 * @returns 현재 큐 깊이
 */
export const fetchQueueDepth = async (): Promise<number> => {
  const res = await fetch(await resolveRequestUrl(SETTINGS_PATH), {
    headers: await authHeaders(),
  });
  if (!res.ok) throw new Error(`GET ${SETTINGS_PATH} failed: ${res.status}`);
  const data = (await res.json()) as { queue_depth: number };
  return data.queue_depth;
};

/**
 * 큐 깊이를 서버에 저장한다.
 *
 * @param queueDepth - 바꿀 큐 깊이
 */
export const saveQueueDepth = async (queueDepth: number): Promise<void> => {
  const res = await fetch(await resolveRequestUrl(SETTINGS_PATH), {
    method: "POST",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify({ queue_depth: queueDepth }),
  });
  if (!res.ok) throw new Error(`POST ${SETTINGS_PATH} failed: ${res.status}`);
};