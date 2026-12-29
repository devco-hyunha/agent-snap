// 스트림 슬라이스 타입 정본.
import type { ChatRow, StreamState } from "../../../types/stream.types";
import type { StoredTurnItem } from "../../../services/types.ts";

export interface StreamStoreInternals {
  readonly state: StreamState;
  pushRow: (row: ChatRow) => void;
  pushOptimisticUser: (
    clientId: string,
    text: string,
    attachmentCount: number,
    images?: readonly { name: string; mediaType: string; data: string }[],
  ) => void;
  markOptimisticFailed: (clientId: string) => void;
  hydrateHistory: (turns: readonly StoredTurnItem[]) => void;
  resolveApproval: (key: string, approved: boolean) => void;
  clearRows: () => void;
  setConnected: (connected: boolean) => void;
  close: () => void;
}