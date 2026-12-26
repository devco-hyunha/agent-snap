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

test("자동 접기: 드래그가 최소(160) 아래로 내려가면 접힘으로 전환된다", () => {
  const store = createLayoutStore();
  // 좌측은 시작 폭에서 큰 음수 델타, 우측은 큰 양수 델타로 최소까지 보낸다.
  store.resizeLeft(store.layout.leftWidth, -1000);
  assert.equal(store.layout.leftWidth, 160);
  assert.equal(store.layout.leftCollapsed, true);
  store.resizeRight(store.layout.rightWidth, 1000);
  assert.equal(store.layout.rightWidth, 160);
  assert.equal(store.layout.rightCollapsed, true);
});

test("접힘 토글은 다른 필드를 건드리지 않는다", () => {
  const store = createLayoutStore();
  store.toggleLeftCollapsed();
  assert.equal(store.layout.rightCollapsed, false);
  assert.equal(store.layout.selectedSession, null);
});