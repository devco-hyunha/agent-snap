// SSE 요청 헤더 조립. 인증 토큰과 마지막 이벤트 커서를 싣는다.
import { LAST_EVENT_ID_HEADER, RETRY_HEADER } from "../../../constants/stream.constants.ts";

/**
 * 스트림 연결 요청 헤더를 만든다. 커서가 있으면 last-event-id를 함께 싣는다.
 *
 * @param getToken - 인증 토큰을 반환하는 함수
 * @param lastAfter - 마지막으로 받은 커서 번호
 * @returns 요청에 싣을 헤더 기록
 */
export const buildStreamHeaders = async (
  getToken: () => Promise<string>,
  lastAfter: number,
): Promise<Record<string, string>> => {
  const headers: Record<string, string> = { Authorization: `Bearer ${await getToken()}` };
  if (lastAfter > 0) headers[LAST_EVENT_ID_HEADER] = String(lastAfter);
  return headers;
};

/** 서버가 보낸 retry 헤더(밀리초)를 읽는다. 숫자가 아니면 기본값에 맡긴다. */
export const retryHeaderMs = (res: Response): number | null => {
  const value = Number(res.headers.get(RETRY_HEADER));
  return Number.isFinite(value) && value > 0 ? value : null;
};