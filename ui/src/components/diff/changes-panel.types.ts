// 변경사항 탭 컴포넌트가 받는 props. 세션 지목과 파일 카드 재료를 담음.
import type { DiffFileView } from "../../types/diff.types.ts";

export interface ChangesPanelProps {
  getSessionId: () => string;
  onSendToChat?: (text: string) => void;
}

export interface DiffFileCardProps {
  file: DiffFileView;
  collapsed: boolean;
  overflowShown: boolean;
  onToggle: () => void;
  onShowMore: () => void;
  onComment: (line: number, text: string) => Promise<void>;
  onRevert: () => Promise<void>;
  onStage?: () => Promise<void>;
  onUnstage?: () => Promise<void>;
  onRevertHunk?: (patch: string) => Promise<void>;
  onSendToChat?: (text: string) => void;
}
