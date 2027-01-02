// diff 파일 카드 헤더 props 정본.
export interface DiffFileHeaderProps {
  path: string;
  totalLines: number;
  collapsed: boolean;
  onToggle: () => void;
  onRevert: () => Promise<void>;
  onStage?: () => Promise<void>;
  onUnstage?: () => Promise<void>;
}
