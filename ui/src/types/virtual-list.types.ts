// 가상화 창 타입. 보이는 행 범위와 위아래 여백 높이를 담음.
export interface VirtualWindow {
  readonly start: number;
  readonly end: number;
  readonly padTop: number;
  readonly padBottom: number;
}