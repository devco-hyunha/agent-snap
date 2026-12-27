// SSE 파서 시험. 서버 서식(event·id·data, 빈 줄 구분)을 그대로 읽는지 본다.
import { test } from "node:test";
import assert from "node:assert/strict";
import { parseSseBlock, splitSseText } from "../src/state/chat/stream/parse.ts";

test("이벤트·id·data 세 칸을 서식대로 읽는다", () => {
  const raw = parseSseBlock('event: assistant_text\nid: 7\ndata: {"after":7}');
  assert.deepEqual(raw, { event: "assistant_text", id: "7", data: '{"after":7}' });
});

test("data가 여러 줄이면 개행으로 이어 붙인다", () => {
  const raw = parseSseBlock("data: 첫줄\ndata: 둘째줄");
  assert.equal(raw?.data, "첫줄\n둘째줄");
});

test("필드가 없는 빈 블록은 events에서 빠진다", () => {
  assert.equal(parseSseBlock("\n: 하트비트\n"), null);
  assert.deepEqual(splitSseText("event: a\ndata: x\n\n\n: 잡음\n\n"), [
    { event: "a", id: "", data: "x" },
  ]);
});