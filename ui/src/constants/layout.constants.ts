// 열 너비 경계 상수. 드래그·클램프 계산과 초기값, 접힌 레일 폭을 같은 값으로 공유한다.
// 열 최소 너비. 이 값 이하로 좁혀지면 해당 열은 접힌다(자동 접힘 기준).
export const LEFT_MIN_WIDTH = 160;
export const RIGHT_MIN_WIDTH = 160;
// 중앙 대화 영역의 최소 너비. 양쪽 열이 이만큼을 남기고 확장한다.
export const CENTER_MIN_WIDTH = 320;
// 열 정적 상한. 동적 상한(창 폭 기준)과 함께 Math.min으로 좁힌다.
export const LEFT_MAX_WIDTH = 560;
export const RIGHT_MAX_WIDTH = 640;
export const DEFAULT_LEFT_WIDTH = 260;
export const DEFAULT_RIGHT_WIDTH = 320;
// 접힌 열이 차지하는 레일 너비. 접기 버튼 하나만 담는 폭.
export const COLLAPSED_RAIL_WIDTH = 40;