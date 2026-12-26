// SSE 수신 store. 행 보관·순서·재시도·복구 커서를 한곳에서 관리.
import { createStore } from "solid-js";
import type { ChatRow, StreamState } from "../../../types/stream.types";
import { mergeRow } from "./merge.ts";

export interface StreamStoreInternals {
  readonly state: StreamState;
  pushRow: (row: ChatRow) => void;
  close: () => void;
}

/**
 * SSE 수신을 위한 스트림 스토어를 생성한다.
 *
 * @returns 스트림 스토어 내부 인터페이스
 */
export const createStreamStore = (): StreamStoreInternals => {
  const [state, setState] = createStore<StreamState>({
    rows: [],
    lastAfter: 0,
    retryAfterMs: 3000,
    connected: false,
  });

  const pushRow = (row: ChatRow) => {
    setState((prev) => {
      const next = mergeRow(prev.rows, row);
      prev.rows = next;
      prev.lastAfter = next.length > 0 ? next[next.length - 1].after : prev.lastAfter;
    });
  };

  return {
    get state() {
      return state;
    },
    pushRow,
    close: () => {
      setState((prev) => {
        prev.connected = false;
      });
    },
  };
};