// 패널 탭 전환 시험. 기본 탭과 전환이 탭 필드만 바꾸는지 확인한다.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createLayoutStore } from "../src/state/layout/layout.ts";

test("기본값: 우측 패널 탭은 'files'로 시작한다", () => {
  const store = createLayoutStore();
  assert.equal(store.layout.rightPanelTab, "files");
});

test("전환: selectPanelTab은 탭 필드만 바꾸고 다른 필드는 그대로다", () => {
  const store = createLayoutStore();
  store.selectPanelTab("chat");
  assert.equal(store.layout.rightPanelTab, "chat");
  assert.equal(store.layout.rightCollapsed, false);
  assert.equal(store.layout.selectedSession, null);
});