// 접힘 전이 시험. 토글이 상태를 뒤집고, 드래그가 최소 아래로 가면 자동 접기되는지 본다.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createLayoutStore } from "../src/state/layout/layout.ts";

test("기본값: 좌·우 모두 펼쳐진 상태로 시작한다", () => {
  const store = createLayoutStore();
  assert.equal(store.layout.leftCollapsed, false);
  assert.equal(store.layout.rightCollapsed, false);
});

test("토글: 누를 때마다 접힘이 뒤집히고 너비 값은 그대로다", () => {
  const store = createLayoutStore();
  const widthBefore = store.layout.leftWidth;
  store.toggleLeftCollapsed();
  assert.equal(store.layout.leftCollapsed, true);
  assert.equal(store.layout.leftWidth, widthBefore);
  store.toggleLeftCollapsed();
  assert.equal(store.layout.leftCollapsed, false);
  store.toggleRightCollapsed();
  assert.equal(store.layout.rightCollapsed, true);
  store.toggleRightCollapsed();
  assert.equal(store.layout.rightCollapsed, false);
});

test("자동 접기: 최소 너비의 40% 바깥에서는 열림을 유지하고 40% 안쪽으로 드래그하면 접힌다", () => {
  const store = createLayoutStore();
  // 좌측 최소 220 → 40%는 88. 100px(40% 바깥)까지는 최소 너비로만 클램프되고 접히지 않는다.
  store.resizeLeft(220, -120);
  assert.equal(store.layout.leftWidth, 220);
  assert.equal(store.layout.leftCollapsed, false);
  // 88px 이하(40% 안쪽)로 드래그하면 자동 접힘.
  store.resizeLeft(220, -132);
  assert.equal(store.layout.leftWidth, 220);
  assert.equal(store.layout.leftCollapsed, true);

  // 우측 최소 260 → 40%는 104. 120px까지는 열림 유지, 104px 이하로 드래그하면 자동 접힘.
  store.resizeRight(260, 140);
  assert.equal(store.layout.rightWidth, 260);
  assert.equal(store.layout.rightCollapsed, false);
  store.resizeRight(260, 156);
  assert.equal(store.layout.rightWidth, 260);
  assert.equal(store.layout.rightCollapsed, true);
});

test("접힘 토글은 다른 필드를 건드리지 않는다", () => {
  const store = createLayoutStore();
  store.toggleLeftCollapsed();
  assert.equal(store.layout.rightCollapsed, false);
  assert.equal(store.layout.selectedSession, null);
});