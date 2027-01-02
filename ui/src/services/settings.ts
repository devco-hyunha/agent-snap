// 설정 연동 함수. 서버 정본 라우트만 부르며 뷰는 네트워크를 모름.
import { authHeaders, resolveRequestUrl } from "../services/auth.ts";
import type { MonitorMode } from "../types/settings.types.ts";

const SETTINGS_PATH = "/settings";

export interface ServerSettingsPayload {
  queue_depth: number;
  language?: string;
  enable_symbol_tools?: boolean;
  enable_web_tools?: boolean;
  enable_execute_tool?: boolean;
  monitor_mode?: MonitorMode;
}

// 적용된 서버 설정 전체 조회.
export const fetchServerSettings = async (): Promise<ServerSettingsPayload> => {
  const res = await fetch(await resolveRequestUrl(SETTINGS_PATH), {
    headers: await authHeaders(),
  });
  if (!res.ok) throw new Error(`GET ${SETTINGS_PATH} failed: ${res.status}`);
  return (await res.json()) as ServerSettingsPayload;
};

// 적용된 큐 깊이 조회(하위 호환).
export const fetchQueueDepth = async (): Promise<number> => {
  const data = await fetchServerSettings();
  return data.queue_depth;
};

// 서버 설정 저장.
export const saveServerSettings = async (payload: ServerSettingsPayload): Promise<void> => {
  const res = await fetch(await resolveRequestUrl(SETTINGS_PATH), {
    method: "POST",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify(payload),
  });
  if (!res.ok) throw new Error(`POST ${SETTINGS_PATH} failed: ${res.status}`);
};

// 큐 깊이 저장(하위 호환).
export const saveQueueDepth = async (queueDepth: number): Promise<void> => {
  await saveServerSettings({ queue_depth: queueDepth });
};
