// SSE 연결 포트. fetch 스트림으로 세션 스트림을 열고 블록을 store로 넘김.
// 실행 중에는 짧은 간격(POLL_ACTIVE_MS)으로 당겨와 실시간 체감을 유지한다.
import {
  DEFAULT_RETRY_MS,
  MAX_RETRY_MS,
  POLL_ACTIVE_MS,
} from "../../../constants/stream.constants.ts";
import { resolveRequestUrl } from "../../../services/auth.ts";
import { buildStreamHeaders, retryHeaderMs } from "./headers.ts";
import { consumeStreamBody } from "./consume.ts";
import type { StreamStoreInternals } from "./types.ts";

/**
 * SSE 연결 포트를 생성한다.
 *
 * @param store - 스트림 스토어
 * @param getToken - 인증 토큰을 반환하는 함수
 * @param isActive - 현재 턴 실행 중 여부 조회(선택). 실행 중이면 짧은 간격으로 재연결.
 */
export const createStreamPort = (
  store: StreamStoreInternals,
  getToken: () => Promise<string>,
  isActive?: () => boolean,
) => {
  let controller: AbortController | null = null;
  let retryTimer: ReturnType<typeof setTimeout> | null = null;
  let activeSessionId = "";
  let inFlight = false;

  const clearRetry = () => {
    if (retryTimer !== null) {
      clearTimeout(retryTimer);
      retryTimer = null;
    }
  };

  const attempt = async (sessionId: string, retryCount: number) => {
    const signal = controller?.signal;
    if (!signal || signal.aborted) return;
    inFlight = true;
    const url = await resolveRequestUrl(`/sessions/${encodeURIComponent(sessionId)}/stream`);
    if (signal.aborted) {
      inFlight = false;
      return;
    }
    try {
      const res = await fetch(url, {
        headers: await buildStreamHeaders(getToken, store.state.lastAfter),
        signal,
      });
      if (signal.aborted) {
        inFlight = false;
        return;
      }
      if (!res.ok || !res.body) {
        inFlight = false;
        store.setConnected(false);
        scheduleRetry(sessionId, retryCount);
        return;
      }
      store.setConnected(true);
      const headerMs = retryHeaderMs(res) ?? DEFAULT_RETRY_MS;
      await consumeStreamBody(res.body, store);
      inFlight = false;
      if (signal.aborted) return;
      store.setConnected(false);
      // 실행 중이면 짧은 간격으로 다음 스냅샷을 당겨 실시간 델타를 즉시 표시한다.
      const nextMs = isActive?.() ? Math.min(headerMs, POLL_ACTIVE_MS) : headerMs;
      scheduleRetry(sessionId, 0, nextMs);
    } catch {
      inFlight = false;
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
      activeSessionId = sessionId;
      clearRetry();
      controller?.abort();
      controller = new AbortController();
      void attempt(sessionId, 0);
    },
    /** 대기 타이머를 건너뛰고 즉시 한 번 당겨온다(턴 전송 직후 호출). */
    nudge: () => {
      if (!activeSessionId || !controller || controller.signal.aborted || inFlight) return;
      clearRetry();
      void attempt(activeSessionId, 0);
    },
    close: () => {
      activeSessionId = "";
      inFlight = false;
      clearRetry();
      controller?.abort();
      controller = null;
      store.setConnected(false);
    },
  };
};
