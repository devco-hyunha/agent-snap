// 연동 계층 네트워크 함수. JSON 요청 전송 및 상태 코드 실패 시 예외 발생.
import { authHeaders, resolveRequestUrl } from "./auth.ts";

/** JSON 본문을 POST로 전송. 상태 코드 실패 시 예외 발생. */
export const postJson = async (path: string, body: unknown): Promise<void> => {
  const url = await resolveRequestUrl(path);
  const res = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error(`POST ${path} failed: ${res.status}`);
};

/** JSON 본문을 POST로 전송하고 응답 JSON 반환. 상태 코드 실패 시 예외 발생. */
export const postJsonFor = async <T>(path: string, body: unknown): Promise<T> => {
  const url = await resolveRequestUrl(path);
  const res = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error(`POST ${path} failed: ${res.status}`);
  return (await res.json()) as T;
};

/** JSON 본문을 GET으로 조회하고 응답 JSON 반환. 상태 코드 실패 시 예외 발생. */
export const getJson = async <T>(path: string): Promise<T> => {
  const url = await resolveRequestUrl(path);
  const res = await fetch(url, { headers: await authHeaders() });
  if (!res.ok) throw new Error(`GET ${path} failed: ${res.status}`);
  return (await res.json()) as T;
};

/** JSON 본문을 PUT으로 전송. 상태 코드 실패 시 예외 발생. */
export const putJson = async (path: string, body: unknown): Promise<void> => {
  const url = await resolveRequestUrl(path);
  const res = await fetch(url, {
    method: "PUT",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error(`PUT ${path} failed: ${res.status}`);
};

/** DELETE 요청 전송. 상태 코드 실패 시 예외 발생. */
export const deleteJson = async (path: string): Promise<void> => {
  const url = await resolveRequestUrl(path);
  const res = await fetch(url, {
    method: "DELETE",
    headers: await authHeaders(),
  });
  if (!res.ok) throw new Error(`DELETE ${path} failed: ${res.status}`);
};
