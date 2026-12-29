// 보관된 세션 모달 props 정본.
import type { SessionSummaryItem } from "../../state/session/types.ts";

export interface ArchivedSessionsModalProps {
  open: boolean;
  items: readonly SessionSummaryItem[];
  onRestore: (id: string) => void;
  onClose: () => void;
}
