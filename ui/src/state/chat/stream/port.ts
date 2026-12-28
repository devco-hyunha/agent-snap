// SSE 연결 포트. fetch 스트림으로 세션 스트림을 열고 블록을 store로 넘김.
// 서버는 커서 이후 스냅샷만 보내고 응답을 끝내므로, 새 이벤트 수신의 길은 재연결뿐이다.
import {
  DEFAULT_RETRY_MS,
  MAX_RETRY_MS,
} from "../../../constants/stream.constants.ts";
import { resolveRequestUrl } from "../../../services/auth.ts";
import { buildStreamHeaders, retryHeaderMs } from "./headers.ts";
import { consumeStreamBody } from "./consume.ts";
import type { StreamStoreInternals } from "./index.ts";

/**
 * SSE 연결 포트를 생성한다. 열면 직전 연결을 끊고 새 세션으로 이어 붙이며,
 * 실패·응답 종료를 지수 백오프로 재연결한다(커서는 매 시도마다 최신 값으로 갱신).
 *
 * @param store - 스트림 스토어
 * @param getToken - 인증 토큰을 반환하는 함수
 * @returns 연결 객체 (open, close)
 */
export const createStreamPort = (
  store: StreamStoreInternals,
  getToken: () => Promise<string>,
) => {
  let controller: AbortController | null = null;
  let retryTimer: ReturnType<typeof setTimeout> | null = null;

  const clearRetry = () => {
    if (retryTimer !== null) {
      clearTimeout(retryTimer);
      retryTimer = null;
    }
  };

  const attempt = async (sessionId: string, retryCount: number) => {
    const signal = controller?.signal;
    if (!signal || signal.aborted) return;
    const url = await resolveRequestUrl(`/sessions/${encodeURIComponent(sessionId)}/stream`);
    if (signal.aborted) return;
    try {
      const res = await fetch(url, {
        headers: await buildStreamHeaders(getToken, store.state.lastAfter),
        signal,
      });
      if (signal.aborted) return;
      if (!res.ok || !res.body) {
        store.setConnected(false);
        scheduleRetry(sessionId, retryCount);
        return;
      }
      store.setConnected(true);
      const baseMs = retryHeaderMs(res) ?? DEFAULT_RETRY_MS;
      await consumeStreamBody(res.body, store);
      if (signal.aborted) return;
      store.setConnected(false);
      // 정상 EOF에서는 재시도 카운터를 초기화해 지수 백오프가 누적되지 않게 한다.
      scheduleRetry(sessionId, 0, baseMs);
    } catch {
      if (signal.aborted) return;
      store.setConnected(false);
      scheduleRetry(sessionId, retryCount);
    }
  };

  const scheduleRetry = (
    sessionId: string,
    retryCount: number,
    baseMs: number = DEFAULT_RETRY_MS,
  ) => {
    clearRetry();
    if (controller?.signal.aborted) return;
    const ms = Math.min(baseMs * 2 ** retryCount, MAX_RETRY_MS);
    retryTimer = setTimeout(() => void attempt(sessionId, retryCount + 1), ms);
  };

  return {
    open: (sessionId: string) => {
      clearRetry();
      controller?.abort();
      controller = new AbortController();
      void attempt(sessionId, 0);
    },
    close: () => {
      clearRetry();
      controller?.abort();
      controller = null;
      store.setConnected(false);
    },
  };
};