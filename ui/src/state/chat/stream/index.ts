// SSE 수신 store. 행 보관·순서·낙관적 사용자 메시지·이력 복원·커서를 한곳에서 관리.
import { createStore } from "solid-js";
import type { ChatRow, StreamState } from "../../../types/stream.types";
import type { StoredTurnItem } from "../../../services/types.ts";
import { historyToRows, mergeHistoryAndLive, mergeRow } from "./merge.ts";
import type { StreamStoreInternals } from "./types.ts";

/** SSE 수신을 위한 스트림 스토어를 생성한다. */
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
      if (row.after > prev.lastAfter) {
        prev.lastAfter = row.after;
      }
    });
  };

  // 낙관적 사용자 메시지 추가. after=0이므로 서버 SSE 커서(lastAfter)를 오염시키지 않는다.
  const pushOptimisticUser = (clientId: string, text: string, attachmentCount: number) => {
    setState((prev) => {
      prev.rows = [
        ...prev.rows,
        {
          after: 0,
          kind: "user_message",
          text,
          meta: { clientId, attachmentCount, pending: true, failed: false },
        },
      ];
    });
  };

  const markOptimisticFailed = (clientId: string) => {
    setState((prev) => {
      const idx = prev.rows.findIndex(
        (r) => r.kind === "user_message" && r.meta?.clientId === clientId,
      );
      if (idx === -1) return;
      const target = prev.rows[idx];
      prev.rows[idx] = {
        ...target,
        meta: { ...target.meta, pending: false, failed: true },
      };
    });
  };

  // 저장된 턴 이력을 앞에 채운다. 라이브 행과 본문이 겹치는 턴은 중복 제거한다.
  const hydrateHistory = (turns: readonly StoredTurnItem[]) => {
    const historyRows = historyToRows(turns);
    setState((prev) => {
      const liveRows = prev.rows.filter((r) => !r.meta?.fromHistory);
      prev.rows = mergeHistoryAndLive(historyRows, liveRows);
    });
  };

  // 결정 통보를 받으면 같은 열쇠의 승인 행을 결정 상태로 바꾼다.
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
    pushOptimisticUser,
    markOptimisticFailed,
    hydrateHistory,
    resolveApproval,
    setConnected,
    close: () => {
      setConnected(false);
    },
  };
};
