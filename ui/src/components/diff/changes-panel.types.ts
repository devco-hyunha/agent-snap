// 변경사항 탭 컴포넌트가 받는 props. 세션 지목과 파일 카드 재료를 담는다.
import type { DiffFileView } from "../../types/diff.types.ts";

export interface ChangesPanelProps {
  getSessionId: () => string;
}

export interface DiffFileCardProps {
  file: DiffFileView;
  collapsed: boolean;
  overflowShown: boolean;
  onToggle: () => void;
  onShowMore: () => void;
  onComment: (line: number, text: string) => Promise<void>;
}