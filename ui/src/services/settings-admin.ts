// 설정 UI(모델·엔드포인트·API 키·규칙) 관리 HTTP 서비스.
import { authHeaders, resolveRequestUrl } from "./auth.ts";
import { getJson, postJson } from "./http.ts";
import type { RuleFileItem, SettingsEndpointItem } from "./types.ts";

export const fetchSettingsConfig = async (): Promise<readonly SettingsEndpointItem[]> => {
  const res = await getJson<{ readonly endpoints: readonly SettingsEndpointItem[] }>("/settings/config");
  return Array.isArray(res.endpoints) ? res.endpoints : [];
};

export const addEndpointConfig = async (name: string, kind: string, baseUrl: string): Promise<void> => {
  await postJson("/settings/endpoints", { name, kind, base_url: baseUrl });
};

export const deleteEndpointConfig = async (name: string): Promise<void> => {
  const url = await resolveRequestUrl("/settings/endpoints");
  const res = await fetch(url, {
    method: "DELETE",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify({ name }),
  });
  if (!res.ok) throw new Error(`DELETE /settings/endpoints failed: ${res.status}`);
};

export const addModelConfig = async (
  endpoint: string,
  name: string,
  id: string,
  contextWindow?: number,
): Promise<void> => {
  await postJson("/settings/models", { endpoint, name, id, context_window: contextWindow });
};

export const deleteModelConfig = async (endpoint: string, name: string): Promise<void> => {
  const url = await resolveRequestUrl("/settings/models");
  const res = await fetch(url, {
    method: "DELETE",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify({ endpoint, name }),
  });
  if (!res.ok) throw new Error(`DELETE /settings/models failed: ${res.status}`);
};

export const saveApiKey = async (endpoint: string, key: string): Promise<void> => {
  const url = await resolveRequestUrl(`/settings/keys/${encodeURIComponent(endpoint)}`);
  const res = await fetch(url, {
    method: "PUT",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify({ key }),
  });
  if (!res.ok) throw new Error(`PUT /settings/keys failed: ${res.status}`);
};

export const deleteApiKey = async (endpoint: string): Promise<void> => {
  const url = await resolveRequestUrl(`/settings/keys/${encodeURIComponent(endpoint)}`);
  const res = await fetch(url, { method: "DELETE", headers: await authHeaders() });
  if (!res.ok) throw new Error(`DELETE /settings/keys failed: ${res.status}`);
};

export const fetchSettingsRules = async (): Promise<readonly RuleFileItem[]> => {
  const res = await getJson<{ readonly rules: readonly RuleFileItem[] }>("/settings/rules");
  return Array.isArray(res.rules) ? res.rules : [];
};

export const saveSettingsRule = async (path: string, content: string): Promise<void> => {
  await postJson("/settings/rules", { path, content });
};
