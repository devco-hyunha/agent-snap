// 열 너비 클램프 순수 계산. 드래그량→너비 변환과 최소·동적·정적 상한을 한곳에서 맡는다.
import {
  CENTER_MIN_WIDTH,
  COLLAPSE_DRAG_RATIO,
  COLLAPSED_RAIL_WIDTH,
  LEFT_MAX_WIDTH,
  LEFT_MIN_WIDTH,
  RIGHT_MAX_WIDTH,
  RIGHT_MIN_WIDTH,
} from "../../constants/layout.constants.ts";
import type {
  ClampFunction,
  MaxWidthCalculator,
  DragWidthCalculator,
} from "../../types/layout-function.types.ts";

/**
 * 값을 주어진 범위 [min, max]로 클램프한다.
 *
 * @param value - 클램프할 값
 * @param min - 최소값
 * @param max - 최대값
 * @returns 클램프된 값
 */
export const clampWidth: ClampFunction = (value, min, max) =>
  Math.min(Math.max(value, min), max);

/**
 * 창 폭에서 반대편 열 점유 폭(열림이면 열 너비, 접힘이면 레일 폭)을 뺀 열의 최대 너비.
 *
 * @param windowWidth - 창 전체 폭
 * @param oppositeOccupancy - 반대편 열이 실제로 차지하는 폭
 * @returns 열의 최대 너비
 */
export const maxPanelWidth: MaxWidthCalculator = (windowWidth, oppositeOccupancy) =>
  windowWidth - CENTER_MIN_WIDTH - oppositeOccupancy;

/**
 * 반대편 열의 점유 폭. 열림이면 열린 열 너비, 접힘이면 레일 폭.
 *
 * @param oppositeWidth - 반대편 열 너비
 * @param oppositeCollapsed - 반대편 열 접힘 여부
 * @returns 반대편 열 점유 폭
 */
export const oppositeOccupancy = (oppositeWidth: number, oppositeCollapsed: boolean): number =>
  oppositeCollapsed ? COLLAPSED_RAIL_WIDTH : oppositeWidth;

/**
 * 드래그에 의한 좌측 너비 변화를 계산한다.
 *
 * @param width - 현재 좌측 너비
 * @param delta - 드래그량
 * @param windowWidth - 창 전체 폭
 * @param oppositeOccupancy - 우측 열 점유 폭
 * @returns 클램프된 새 좌측 너비
 */
export const leftWidthFromDrag: DragWidthCalculator = (width, delta, windowWidth, oppositeOccupancy) =>
  clampWidth(width + delta, LEFT_MIN_WIDTH, Math.min(maxPanelWidth(windowWidth, oppositeOccupancy), LEFT_MAX_WIDTH));

/**
 * 드래그에 의한 우측 너비 변화를 계산한다.
 *
 * @param width - 현재 우측 너비
 * @param delta - 드래그량
 * @param windowWidth - 창 전체 폭
 * @param oppositeOccupancy - 좌측 열 점유 폭
 * @returns 클램프된 새 우측 너비
 */
export const rightWidthFromDrag: DragWidthCalculator = (width, delta, windowWidth, oppositeOccupancy) =>
  clampWidth(width - delta, RIGHT_MIN_WIDTH, Math.min(maxPanelWidth(windowWidth, oppositeOccupancy), RIGHT_MAX_WIDTH));

/** 원시 드래그 너비가 최소 크기의 40% 안쪽이면 자동 접힘 대상인지 판별한다. */
export const shouldAutoCollapse = (rawWidth: number, minWidth: number): boolean =>
  rawWidth <= minWidth * COLLAPSE_DRAG_RATIO;