// 연동 계층 네트워크 함수. JSON 본문을 보내고 응답 상태를 예외로 알린다(뷰 직접 호출 금지 관행의 연동 지점).
import { authHeaders, resolveRequestUrl } from "./auth.ts";

/** JSON 본문을 POST로 보내는 연동 함수. 상태 코드가 실패면 예외를 낸다. */
export const postJson = async (path: string, body: unknown): Promise<void> => {
  const url = await resolveRequestUrl(path);
  const res = await fetch(url, {
    method: "POST",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error(`POST ${path} failed: ${res.status}`);
};

/** JSON 본문을 GET으로 보내고 응답 JSON을 반환한다. 상태 코드가 실패면 예외를 낸다. */
export const getJson = async <T>(path: string): Promise<T> => {
  const url = await resolveRequestUrl(path);
  const res = await fetch(url, { headers: await authHeaders() });
  if (!res.ok) throw new Error(`GET ${path} failed: ${res.status}`);
  return (await res.json()) as T;
};

/** JSON 본문을 PUT으로 보내는 연동 함수. 상태 코드가 실패면 예외를 낸다. */
export const putJson = async (path: string, body: unknown): Promise<void> => {
  const url = await resolveRequestUrl(path);
  const res = await fetch(url, {
    method: "PUT",
    headers: { "Content-Type": "application/json", ...(await authHeaders()) },
    body: JSON.stringify(body),
  });
  if (!res.ok) throw new Error(`PUT ${path} failed: ${res.status}`);
};

/** DELETE 요청을 보내는 연동 함수. 상태 코드가 실패면 예외를 낸다. */
export const deleteJson = async (path: string): Promise<void> => {
  const url = await resolveRequestUrl(path);
  const res = await fetch(url, {
    method: "DELETE",
    headers: await authHeaders(),
  });
  if (!res.ok) throw new Error(`DELETE ${path} failed: ${res.status}`);
};