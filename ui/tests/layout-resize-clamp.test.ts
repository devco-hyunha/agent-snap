// 너비 클램프 시험. 드래그 계산과 store 반영이 최소·동적·정적 최대 경계를 지키는지 본다.
// 최대는 반대편 열 점유 폭(열림이면 열 너비, 접힘이면 레일 폭)에 따라 달라진다.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  CENTER_MIN_WIDTH,
  COLLAPSED_RAIL_WIDTH,
  LEFT_MAX_WIDTH,
  LEFT_MIN_WIDTH,
  RIGHT_MAX_WIDTH,
  RIGHT_MIN_WIDTH,
} from "../src/constants/layout.constants.ts";
import { clampWidth, maxPanelWidth, oppositeOccupancy, leftWidthFromDrag, rightWidthFromDrag } from "../src/state/layout/layout-resize.ts";
import { createLayoutStore } from "../src/state/layout/layout.ts";

// 창 폭 예시.
const WIN = 1200;

test("clampWidth: 범위 안 값은 그대로, 밖은 최소·최대로 좁힌다", () => {
  assert.equal(clampWidth(300, LEFT_MIN_WIDTH, 500), 300);
  assert.equal(clampWidth(100, LEFT_MIN_WIDTH, 500), LEFT_MIN_WIDTH);
  assert.equal(clampWidth(10000, LEFT_MIN_WIDTH, 500), 500);
});

test("최소 너비는 레일 폭보다 넓고 상한보다 좁다", () => {
  assert.ok(LEFT_MIN_WIDTH > COLLAPSED_RAIL_WIDTH);
  assert.ok(RIGHT_MIN_WIDTH > COLLAPSED_RAIL_WIDTH);
  assert.ok(LEFT_MIN_WIDTH < LEFT_MAX_WIDTH);
  assert.ok(RIGHT_MIN_WIDTH < RIGHT_MAX_WIDTH);
});

test("최대 계산: 창 폭에서 중앙 최소와 반대편 점유 폭을 뺀다", () => {
  assert.equal(maxPanelWidth(WIN, 320), WIN - CENTER_MIN_WIDTH - 320);
  // 반대편이 접히면 레일 폭만 빼므로 최대가 더 넓어진다.
  assert.equal(maxPanelWidth(WIN, COLLAPSED_RAIL_WIDTH), WIN - CENTER_MIN_WIDTH - COLLAPSED_RAIL_WIDTH);
  const open = maxPanelWidth(WIN, 320);
  const collapsed = maxPanelWidth(WIN, COLLAPSED_RAIL_WIDTH);
  assert.ok(collapsed > open, "반대편 접힘이 열림보다 최대가 넓다");
});

test("oppositeOccupancy: 열림이면 열 너비, 접힘이면 레일 폭", () => {
  assert.equal(oppositeOccupancy(320, false), 320);
  assert.equal(oppositeOccupancy(320, true), COLLAPSED_RAIL_WIDTH);
});

test("좌측 드래그: 이동량만큼 넓어지고 최소·상한을 넘지 않는다", () => {
  const oppOpen = 320;
  const leftLimitOpen = Math.min(maxPanelWidth(WIN, oppOpen), LEFT_MAX_WIDTH);
  assert.equal(leftWidthFromDrag(260, 40, WIN, oppOpen), 300);
  assert.equal(leftWidthFromDrag(260, -1000, WIN, oppOpen), LEFT_MIN_WIDTH);
  assert.equal(leftWidthFromDrag(260, 1000, WIN, oppOpen), leftLimitOpen);
});

test("우측 드래그: 왼쪽으로 갈수록 넓어지고 최소·상한을 넘지 않는다", () => {
  const oppOpen = 260;
  const rightLimitOpen = Math.min(maxPanelWidth(WIN, oppOpen), RIGHT_MAX_WIDTH);
  assert.equal(rightWidthFromDrag(320, -40, WIN, oppOpen), 360);
  assert.equal(rightWidthFromDrag(320, 1000, WIN, oppOpen), RIGHT_MIN_WIDTH);
  assert.equal(rightWidthFromDrag(320, -1000, WIN, oppOpen), rightLimitOpen);
});

test("store: resize가 기준 너비에 누적 델타를 더해 최소·최대로 클램프하고 자동 접기한다", () => {
  const store = createLayoutStore();
  const startLeft = store.layout.leftWidth;
  // 창 폭 기본 1200, 우측 기본 320 → 좌측 동적 상한 = 1200-320-320 = 560 (정적 상한과 동일).
  store.resizeLeft(startLeft, 100000);
  assert.equal(store.layout.leftWidth, LEFT_MAX_WIDTH);
  store.resizeLeft(startLeft, -100000);
  assert.equal(store.layout.leftWidth, LEFT_MIN_WIDTH);
  assert.equal(store.layout.leftCollapsed, true);
  // 우측은 델타 방향이 반대(음수 이동)다.
  const startRight = store.layout.rightWidth;
  store.resizeRight(startRight, -100000);
  assert.equal(store.layout.rightWidth, RIGHT_MAX_WIDTH);
  store.resizeRight(startRight, 100000);
  assert.equal(store.layout.rightWidth, RIGHT_MIN_WIDTH);
  assert.equal(store.layout.rightCollapsed, true);
});

test("store 누적 델타: 같은 기준 너비로 연속 호출하면 마지막 델타가 최종 너비다(중복 적용 없음)", () => {
  const store = createLayoutStore();
  const start = store.layout.leftWidth; // 260
  // 핸들이 move마다 (baseWidth, 누적 델타)를 넘긴다 → store는 baseWidth 기준으로 재계산.
  store.resizeLeft(start, 40);
  const afterFirst = store.layout.leftWidth;
  assert.equal(afterFirst, 300, "첫 move: 260+40");
  store.resizeLeft(start, 70);
  assert.equal(store.layout.leftWidth, 330, "두 번째 move는 누적 70 기준(300+30 아님)");
});