// 세션 목록 단일 행 props 정본.
import type { SessionRunStatus } from "../../state/session/types.ts";

export interface SessionRowProps {
  id: string;
  label: string;
  status: SessionRunStatus;
  selected: boolean;
  pinned: boolean;
  editing: boolean;
  onSelect: (id: string) => void;
  onStartRename: (id: string) => void;
  onCommitRename: (id: string, nextName: string) => void;
  onCancelRename: () => void;
  onCopyId: (id: string) => void;
  onTogglePin: (id: string) => void;
  onFork: (id: string) => void;
  onArchive: (id: string) => void;
}
