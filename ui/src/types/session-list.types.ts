// 좌측 세션 목록 props 정본. 선택 값과 선택 함수는 레이아웃 store 정본에서 흐른다.
export interface SessionListProps {
  show: boolean;
  onToggle: () => void;
  selectedSession: string | null;
  onSelect: (id: string) => void;
  /** 새 세션 만들기. 서버에서 ID를 받아 목록·선택을 갱신한다. */
  onCreate: () => void;
}
