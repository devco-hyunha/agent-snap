// 경계 드래그 핸들 상수. 경계 두께·커서·배치 클래스를 한곳에 둔다.
// 경계 두께. 조립 격자 경계 칸과 핸들 칸이 같은 값을 쓴다.
export const RESIZE_HANDLE_PX = 6;
export const RESIZE_HANDLE_CURSOR = "col-resize";
export const RESIZE_HANDLE_CLASS = "h-full w-full touch-none select-none bg-transparent transition-colors duration-150 hover:bg-line active:bg-line cursor-[var(--resize-cursor)]";
