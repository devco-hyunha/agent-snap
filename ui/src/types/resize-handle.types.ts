// 경계 드래그 핸들 타입. 좌·우 구분 값과 핸들 props, 드래그 상태를 담는다.
export type ResizeSide = "left" | "right";

// 핸들 하나가 받는 props. 접힘 여부와 드래그 기준 너비·누적 델타를 store 액션에 넘긴다.
export interface ResizeHandleProps {
  side: ResizeSide;
  width: number;
  collapsed: boolean;
  onResize: (baseWidth: number, delta: number) => void;
}

// 핸들이 드래그 중에만 유지하는 임시 상태. 시작 너비와 시작 지점을 담는다.
export interface ResizeDragState {
  baseWidth: number;
  startX: number;
}