// T1 세션 UX(상단 고정 정렬·토글) 단위 시험.
import assert from "node:assert/strict";
import test from "node:test";
import { sortSessionsWithPins, togglePinId } from "../src/state/session/session-pins.ts";

test("고정된 세션은 목록 상단에 배치되고 나머지 순서를 유지한다", () => {
  const sorted = sortSessionsWithPins(["s1", "s2", "s3", "s4"], ["s3", "s1"]);
  assert.deepEqual(sorted, ["s1", "s3", "s2", "s4"]);
});

test("togglePinId는 없는 ID를 추가하고 이미 있는 ID를 해제한다", () => {
  const added = togglePinId(["s1"], "s2");
  assert.deepEqual(added, ["s2", "s1"]);
  const removed = togglePinId(added, "s2");
  assert.deepEqual(removed, ["s1"]);
});
