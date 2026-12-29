// 모달 접근성 순수 로직 시험. Esc 닫기 판별과 닫힘 후 포커스 복귀를 검증.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  canRestoreFocus,
  restoreFocusTo,
  shouldCloseModalOnKey,
} from "../src/state/common/modal-focus.ts";

test("Escape 키는 IME 조합 중이 아닐 때만 모달을 닫는다", () => {
  assert.equal(shouldCloseModalOnKey("Escape", false), true);
  assert.equal(shouldCloseModalOnKey("Escape", true), false);
  assert.equal(shouldCloseModalOnKey("Enter", false), false);
});

test("연결된 이전 요소에만 포커스를 복귀한다", () => {
  let focused = 0;
  const connected = { isConnected: true, focus: () => { focused += 1; } };
  const detached = { isConnected: false, focus: () => { focused += 1; } };

  assert.equal(canRestoreFocus(connected), true);
  assert.equal(canRestoreFocus(detached), false);
  assert.equal(canRestoreFocus(null), false);

  assert.equal(restoreFocusTo(connected), true);
  assert.equal(focused, 1);
  assert.equal(restoreFocusTo(detached), false);
  assert.equal(focused, 1);
});
