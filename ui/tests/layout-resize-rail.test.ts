// 접힌 레일과 드래그 너비 경계 시험. 레일 폭 상수와 접힘·드래그 너비 전이를 한 책임으로 본다.
import { test } from "node:test";
import assert from "node:assert/strict";
import { COLLAPSED_RAIL_WIDTH, LEFT_MIN_WIDTH, RIGHT_MIN_WIDTH } from "../src/constants/layout.constants.ts";
import { leftWidthFromDrag, rightWidthFromDrag } from "../src/state/layout/layout-resize.ts";

// 접힘 상태 레일 폭. 핸들 없는 열 한 칸 폭이다.
const RAIL = COLLAPSED_RAIL_WIDTH;
const WIN = 1200;

test("레일 폭: 접힌 열 한 칸 값이고 최소 너비보다 작다", () => {
  assert.equal(RAIL, 40);
  assert.ok(RAIL < LEFT_MIN_WIDTH);
  assert.ok(RAIL < RIGHT_MIN_WIDTH);
});

test("드래그 너비: 레일 폭에서 늘려도 최소로, 줄여도 최소로 좁혀진다", () => {
  // 반대편은 열려 있는 상태(점유 폭 320)로 둔다.
  assert.equal(leftWidthFromDrag(RAIL, 30, WIN, 320), LEFT_MIN_WIDTH);
  assert.equal(leftWidthFromDrag(RAIL, -30, WIN, 320), LEFT_MIN_WIDTH);
  assert.equal(rightWidthFromDrag(RAIL, -30, WIN, 320), RIGHT_MIN_WIDTH);
  assert.equal(rightWidthFromDrag(RAIL, 30, WIN, 320), RIGHT_MIN_WIDTH);
});