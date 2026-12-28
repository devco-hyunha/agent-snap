// SSE 수신 store. 행 보관·순서·재시도·복구 커서를 한곳에서 관리.
import { createStore } from "solid-js";
import type { ChatRow, StreamState } from "../../../types/stream.types";
import { mergeRow } from "./merge.ts";

export interface StreamStoreInternals {
  readonly state: StreamState;
  pushRow: (row: ChatRow) => void;
  resolveApproval: (key: string, approved: boolean) => void;
  setConnected: (connected: boolean) => void;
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

  // 결정 통보를 받으면 같은 열쇠의 승인 행을 결정 상태로 바꾼다. 카드 버튼이 남아 있지 않게 한다.
  const resolveApproval = (key: string, approved: boolean) => {
    setState((prev) => {
      const idx = prev.rows.findIndex((row) => row.meta?.approvalKey === key);
      if (idx === -1) return;
      const target = prev.rows[idx];
      prev.rows[idx] = {
        ...target,
        meta: { ...target.meta, approvalState: approved ? "approved" : "denied" },
      };
    });
  };

  const setConnected = (connected: boolean) => {
    setState((prev) => {
      prev.connected = connected;
    });
  };

  return {
    get state() {
      return state;
    },
    pushRow,
    resolveApproval,
    setConnected,
    close: () => {
      setConnected(false);
    },
  };
};