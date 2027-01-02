// 터미널 다중 탭 상태 전이 및 네이티브 연동 비-Tauri 폴백 시험.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  MAX_TERMINAL_TABS,
  addTerminalTab,
  closeTerminalTab,
  createInitialTerminalTabs,
  selectTerminalTab,
} from "../src/state/terminal/terminal-tabs-state.ts";
import {
  listenOpenWorkspaceEvent,
  pickWorkspaceFolder,
  saveTextWithDialog,
} from "../src/services/native.ts";

test("터미널 다중 탭 추가·선택·닫기 및 최대 6개 상한이 동작한다", () => {
  let state = createInitialTerminalTabs();
  assert.deepEqual(state.tabs, [1]);
  assert.equal(state.activeId, 1);

  for (let i = 0; i < MAX_TERMINAL_TABS + 2; i++) {
    state = addTerminalTab(state);
  }
  assert.equal(state.tabs.length, MAX_TERMINAL_TABS);
  assert.deepEqual(state.tabs, [1, 2, 3, 4, 5, 6]);
  assert.equal(state.activeId, 6);

  state = selectTerminalTab(state, 3);
  assert.equal(state.activeId, 3);
  state = selectTerminalTab(state, 999);
  assert.equal(state.activeId, 3);

  state = closeTerminalTab(state, 2);
  assert.deepEqual(state.tabs, [1, 3, 4, 5, 6]);
  assert.equal(state.activeId, 3);

  state = closeTerminalTab(state, 3);
  assert.deepEqual(state.tabs, [1, 4, 5, 6]);
  assert.equal(state.activeId, 6);

  for (const id of [6, 5, 4, 1]) {
    state = closeTerminalTab(state, id);
  }
  assert.deepEqual(state.tabs, [1]);
  assert.equal(state.activeId, 1);
});

test("비-Tauri 환경에서 네이티브 다이얼로그·이벤트 함수가 안전하게 폴백한다", async () => {
  assert.equal(await pickWorkspaceFolder(), null);
  assert.equal(await saveTextWithDialog("chat.md", "hello"), false);
  const unlisten = await listenOpenWorkspaceEvent(() => {});
  assert.equal(typeof unlisten, "function");
  unlisten();
});
