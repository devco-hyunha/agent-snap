// 가상화 창 계산. 꼬리 TAIL_ROWS 행은 항상 비가상화로 그린다.
import { ROW_HEIGHT, TAIL_ROWS } from "../../constants/chat.constants";
import type { VirtualWindow } from "../../types/virtual-list.types";

export { TAIL_ROWS };

/**
 * 스크롤 위치에서 그릴 행 범위를 계산한다.
 *
 * @param rowCount - 전체 행 개수
 * @param scrollTop - 현재 스크롤top 값
 * @param viewportHeight - 컨테이너 보이는 높이
 * @returns 그릴 행 범위와 위아래 여백 높이
 */
export const computeVirtualWindow = (
  rowCount: number,
  scrollTop: number,
  viewportHeight: number,
): VirtualWindow => {
  const tailStart = Math.max(0, rowCount - TAIL_ROWS);
  if (tailStart === 0) return { start: 0, end: 0, padTop: 0, padBottom: 0 };
  const start = Math.max(0, Math.floor(scrollTop / ROW_HEIGHT) - 1);
  const visible = Math.ceil(viewportHeight / ROW_HEIGHT) + 2;
  const end = Math.min(tailStart, start + visible);
  return {
    start,
    end,
    padTop: start * ROW_HEIGHT,
    padBottom: (tailStart - end) * ROW_HEIGHT,
  };
};