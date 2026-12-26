// 창 폭 맞춤 순수 함수 시험. 열 짝이 중앙 최소를 지키며 창 안에 들어오는지 본다.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  CENTER_MIN_WIDTH,
  COLLAPSED_RAIL_WIDTH,
  LEFT_MIN_WIDTH,
  RIGHT_MIN_WIDTH,
} from "../src/constants/layout.constants.ts";
import { RESIZE_HANDLE_PX } from "../src/constants/resize.constants.ts";
import { fitPanels } from "../src/state/layout/layout-fit.ts";

const seams = (leftOpen: boolean, rightOpen: boolean) =>
  (leftOpen ? RESIZE_HANDLE_PX : 0) + (rightOpen ? RESIZE_HANDLE_PX : 0);

test("창 안에 이미 들어오면 너비를 그대로 둔다", () => {
  const out = fitPanels(1200, false, false, 260, 320);
  assert.equal(out.leftWidth, 260);
  assert.equal(out.rightWidth, 320);
});

test("한 쪽을 최대로 벌린 뒤 다른 쪽을 열면 중앙 최소가 남도록 축소한다", () => {
  // 창 폭 856, 우측 접힘으로 좌측을 최대(496)까지 벌린 상태.
  const leftMax = 496;
  // 우측을 열림으로 바꾸면 좌측 496 + 우측 320 + 중앙 320 + seam 12로 856을 넘는다.
  const out = fitPanels(856, false, false, leftMax, 320);
  const total = out.leftWidth + out.rightWidth + CENTER_MIN_WIDTH + seams(true, true);
  assert.ok(total <= 856, "전체 폭이 창 폭 이하");
  assert.ok(out.leftWidth >= LEFT_MIN_WIDTH, "좌측은 최소 이상");
  assert.ok(out.rightWidth >= RIGHT_MIN_WIDTH, "우측은 최소 이상");
  // 두 열이 모두 줄어 비례 축소됐음을 확인.
  assert.ok(out.leftWidth < leftMax, "좌측 축소");
  assert.ok(out.rightWidth < 320, "우측 축소");
});

test("창이 좁아지면 열린 열이 비례 축소한다", () => {
  const out = fitPanels(900, false, false, 400, 300);
  // 400 + 300 + 320 + 12 = 1032 → 900에 맞춰 축소 (비례).
  const total = out.leftWidth + out.rightWidth + CENTER_MIN_WIDTH + seams(true, true);
  assert.ok(total <= 900);
  assert.ok(out.leftWidth >= LEFT_MIN_WIDTH);
  assert.ok(out.rightWidth >= RIGHT_MIN_WIDTH);
  assert.ok(out.leftWidth < 400);
  assert.ok(out.rightWidth < 300);
});

test("접힌 쪽은 너비를 그대로 두고 열린 쪽만 축소한다", () => {
  // 좌측 접힘(40) + 우측 열린 320. 창 600이면 중앙 320 + 레일 40 + seam 6 + 우측 320 → 초과.
  const out = fitPanels(600, true, false, 40, 320);
  assert.equal(out.leftWidth, 40, "접힌 좌측은 그대로");
  const total = COLLAPSED_RAIL_WIDTH + out.rightWidth + CENTER_MIN_WIDTH + seams(false, true);
  assert.ok(total <= 600);
  assert.ok(out.rightWidth >= RIGHT_MIN_WIDTH);
  assert.ok(out.rightWidth < 320);
});