// 접기·열기 버튼이 받는 props. 세션 목록과 패널이 함께 쓴다.
export interface CollapseButtonProps {
  show: boolean;
  onToggle: () => void;
  class?: string;
}