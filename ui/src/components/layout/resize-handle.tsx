// 경계 드래그 핸들 뷰. 포인터 드래그를 이동 델타로 store 액션에 넘긴다.
import { onCleanup } from "solid-js";
import { RESIZE_HANDLE_CLASS } from "../../constants/resize.constants.ts";
import { getLocale } from "../../constants/locale";
import type { ResizeDragState, ResizeHandleProps } from "../../types/resize-handle.types";

// 왜 원시 div인지 근거: Kobalte Resizable은 그룹 내 Panel 형제만 크기를 관리하는 구조다('패널 그룹 내 드래그 리사이즈' 설명과 다름).
// 이 앱은 그리드 열 5칸(콜랩스 레일·세임·중앙) 레이아웃이라 핸들이 Panel 요소로 둘러싸이지 않는다.
// 따라서 드래그 메커니즘만 원시 포인터 이벤트로 유지하고, store 계산(leftWidthFromDrag 등)은 그대로 재사용한다.
/**
 * 좌·우 열 경계의 드래그 핸들을 그린다. 뷰는 시작 지점만 기억하고 이동 델타만 store로 넘긴다. 너비 계산·저장은 store가 맡는다.
 *
 * @param props - 기준 너비·접힘 여부와 이동 델타마다 반영할 store 액션
 * @returns 경계 드래그 핸들
 */
export const ResizeHandle = (props: ResizeHandleProps) => {
  const t = getLocale();
  let drag: ResizeDragState | null = null;

  const handlePointerMove = (event: PointerEvent) => {
    if (drag === null) return;
    // 시작 너비에 시작 지점 대비 이동 델타를 더한다. store는 같은 기준으로 계산하므로 move마다 중복되지 않는다.
    props.onResize(drag.baseWidth, event.clientX - drag.startX);
  };

  const endDrag = () => {
    drag = null;
  };

  const handlePointerCancel = () => {
    if (drag === null) return;
    // 취소는 시작 너비로 되돌린다.
    props.onResize(drag.baseWidth, 0);
    drag = null;
  };

  const handlePointerDown = (event: PointerEvent) => {
    if (props.collapsed) return;
    event.preventDefault();
    drag = { baseWidth: props.width, startX: event.clientX };
  };

  window.addEventListener("pointermove", handlePointerMove);
  window.addEventListener("pointerup", endDrag);
  window.addEventListener("pointercancel", handlePointerCancel);
  onCleanup(() => {
    window.removeEventListener("pointermove", handlePointerMove);
    window.removeEventListener("pointerup", endDrag);
    window.removeEventListener("pointercancel", handlePointerCancel);
  });

  return (
    <div
      class={`${RESIZE_HANDLE_CLASS} ${props.collapsed ? "invisible" : ""}`}
      role="separator"
      aria-orientation="vertical"
      aria-label={props.side === "left" ? t.ARIA_SEAM_LEFT : t.ARIA_SEAM_RIGHT}
      onPointerDown={handlePointerDown}
    />
  );
};