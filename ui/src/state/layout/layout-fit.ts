// 창 폭 맞춤 순수 계산. 열 짝이 중앙 최소·경계를 지키며 창 안에 들게 정렬한다.
import { CENTER_MIN_WIDTH, COLLAPSED_RAIL_WIDTH, LEFT_MIN_WIDTH, RIGHT_MIN_WIDTH } from "../../constants/layout.constants.ts";
import { RESIZE_HANDLE_PX } from "../../constants/resize.constants.ts";
import type { FitPanelsFunction } from "../../types/layout-function.types.ts";

/**
 * 창 폭에 맞춰 열 너비를 정렬한다. 중앙 최소·경계를 지키고, 두 열 합이 창을 넘으면 열려 있는 열만 최소까지 비례 축소한다.
 *
 * @param windowWidth - 창 전체 폭
 * @param leftCollapsed - 좌측 접힘 여부
 * @param rightCollapsed - 우측 접힘 여부
 * @param leftWidth - 현재 좌측 너비
 * @param rightWidth - 현재 우측 너비
 * @returns 창에 맞춘 열 너비
 */
export const fitPanels: FitPanelsFunction = (
  windowWidth,
  leftCollapsed,
  rightCollapsed,
  leftWidth,
  rightWidth,
) => {
  const seams = ((leftCollapsed ? 0 : 1) + (rightCollapsed ? 0 : 1)) * RESIZE_HANDLE_PX;
  // 중앙 최소를 남기고 열이 쓸 수 있는 폭.
  const budget = windowWidth - CENTER_MIN_WIDTH - seams;
  const fixedLeft = leftCollapsed ? COLLAPSED_RAIL_WIDTH : 0;
  const fixedRight = rightCollapsed ? COLLAPSED_RAIL_WIDTH : 0;
  const openLeft = leftCollapsed ? 0 : leftWidth;
  const openRight = rightCollapsed ? 0 : rightWidth;
  const total = fixedLeft + fixedRight + openLeft + openRight;

  // 이미 창 안에 들어오면 그대로 둔다.
  if (total <= budget) return { leftWidth, rightWidth };

  // 두 열의 합이 창을 넘으면 열려 있는 열만 비례로 축소한다(각각 최소는 지킴).
  const shrink = total - budget;
  const openTotal = openLeft + openRight;
  if (openTotal <= 0) return { leftWidth, rightWidth };

  let shrunkLeft = Math.max(LEFT_MIN_WIDTH, openLeft - Math.round((shrink * openLeft) / openTotal));
  let shrunkRight = Math.max(RIGHT_MIN_WIDTH, openRight - Math.round((shrink * openRight) / openTotal));
  // 한쪽이 최소 너비에 먼저 닿아 초과분이 남으면 반대쪽 열린 열에서 최소 한도까지 추가 흡수한다.
  if (!leftCollapsed && !rightCollapsed) {
    const overflow = fixedLeft + fixedRight + shrunkLeft + shrunkRight - budget;
    if (overflow > 0) {
      if (shrunkLeft > LEFT_MIN_WIDTH) {
        shrunkLeft = Math.max(LEFT_MIN_WIDTH, shrunkLeft - overflow);
      } else if (shrunkRight > RIGHT_MIN_WIDTH) {
        shrunkRight = Math.max(RIGHT_MIN_WIDTH, shrunkRight - overflow);
      }
    }
  }
  return {
    leftWidth: leftCollapsed ? leftWidth : shrunkLeft,
    rightWidth: rightCollapsed ? rightWidth : shrunkRight,
  };
};