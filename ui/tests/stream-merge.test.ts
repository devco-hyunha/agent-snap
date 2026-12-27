// 스트림 순서 시험. after 번호가 권위인지, 델타가 한 행으로 이어 붙는지 본다.
import { test } from "node:test";
import assert from "node:assert/strict";
import { mergeRow, filterAfter } from "../src/state/chat/stream/merge.ts";
import type { ChatRow } from "../src/types/stream.types";

const row = (after: number, kind: ChatRow["kind"], text = ""): ChatRow => ({ after, kind, text });

test("연속 어시스턴트 델타는 after가 1 차이일 때 한 행으로 이어 붙인다", () => {
  const merged = mergeRow([row(5, "assistant_text", "안")], row(6, "assistant_text", "녕"));
  assert.equal(merged.length, 1);
  assert.equal(merged[0].text, "안녕");
  assert.equal(merged[0].after, 6);
});

test("after가 1만큼 뛰면 이어 붙이지 않고 새 행으로 추가한다", () => {
  const merged = mergeRow([row(5, "assistant_text", "가")], row(8, "assistant_text", "나"));
  assert.equal(merged.length, 2);
});

test("어시스턴트 외 이벤트는 어떤 조건에서도 새 행이다", () => {
  const merged = mergeRow([row(5, "tool_call", "읽기")], row(6, "tool_result", "완료"));
  assert.equal(merged.length, 2);
});

test("filterAfter는 커서 이하 행만 제거한다", () => {
  const kept = filterAfter([row(1, "assistant_text"), row(2, "assistant_text"), row(3, "assistant_text")], 1);
  assert.deepEqual(kept.map((r) => r.after), [2, 3]);
});