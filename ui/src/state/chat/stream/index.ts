// SSE 수신 store. 행 보관·순서·낙관적 사용자 메시지·이력 복원·커서를 한곳에서 관리.
import { createStore } from "solid-js";
import type { ChatRow, StreamState } from "../../../types/stream.types";
import type { StoredTurnItem } from "../../../services/types.ts";
import { historyToRows, mergeHistoryAndLive, mergeRow } from "./merge.ts";
import type { StreamStoreInternals } from "./types.ts";

/** SSE 수신을 위한 스트림 스토어를 생성함. */
export const createStreamStore = (): StreamStoreInternals => {
  const [state, setState] = createStore<StreamState>({
    rows: [],
    lastAfter: 0,
    retryAfterMs: 3000,
    connected: false,
  });

  let storedHistory: ChatRow[] = [];
  let liveRows: ChatRow[] = [];

  const syncRows = (prev: StreamState) => {
    prev.rows = mergeHistoryAndLive(storedHistory, liveRows);
  };

  const pushRow = (row: ChatRow) => {
    setState((prev) => {
      liveRows = mergeRow(liveRows, row);
      syncRows(prev);
      if (row.after > prev.lastAfter) {
        prev.lastAfter = row.after;
      }
    });
  };

  // 낙관적 사용자 메시지 추가. after=0이므로 서버 SSE 커서(lastAfter)를 오염시키지 않음.
  const pushOptimisticUser = (
    clientId: string,
    text: string,
    attachmentCount: number,
    images?: readonly { name: string; mediaType: string; data: string }[],
  ) => {
    setState((prev) => {
      liveRows = [
        ...liveRows,
        {
          after: 0,
          kind: "user_message",
          text,
          meta: { clientId, attachmentCount, images, pending: true, failed: false },
        },
      ];
      syncRows(prev);
    });
  };

  const markOptimisticFailed = (clientId: string) => {
    setState((prev) => {
      const idx = liveRows.findIndex(
        (r) => r.kind === "user_message" && r.meta?.clientId === clientId,
      );
      if (idx === -1) return;
      const target = liveRows[idx];
      liveRows = [
        ...liveRows.slice(0, idx),
        { ...target, meta: { ...target.meta, pending: false, failed: true } },
        ...liveRows.slice(idx + 1),
      ];
      syncRows(prev);
    });
  };

  // 저장된 턴 이력 앞부분 채움(라이브 행과 본문 중복 제거)
  const hydrateHistory = (turns: readonly StoredTurnItem[]) => {
    storedHistory = historyToRows(turns);
    setState((prev) => {
      syncRows(prev);
    });
  };

  // 결정 통보를 받으면 같은 열쇠의 승인 행을 결정 상태로 바꿈.
  const resolveApproval = (key: string, approved: boolean) => {
    setState((prev) => {
      const idx = liveRows.findIndex((row) => row.meta?.approvalKey === key);
      if (idx === -1) return;
      const target = liveRows[idx];
      liveRows = [
        ...liveRows.slice(0, idx),
        { ...target, meta: { ...target.meta, approvalState: approved ? "approved" : "denied" } },
        ...liveRows.slice(idx + 1),
      ];
      syncRows(prev);
    });
  };

  const setConnected = (connected: boolean) => {
    setState((prev) => {
      prev.connected = connected;
    });
  };

  const clearRows = () => {
    storedHistory = [];
    liveRows = [];
    setState((prev) => {
      prev.rows = [];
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
    clearRows,
    setConnected,
    close: () => {
      setConnected(false);
    },
  };
};
