// 변환 시험. 서버 이벤트 9종 정본이 대화 행으로 바뀌는지, 망가진 데이터가 터지지 않는지 본다.
import { test } from "node:test";
import assert from "node:assert/strict";
import { rawEventToRow } from "../src/state/chat/stream/convert.ts";
import type { RawEvent } from "../src/types/stream.types";

const raw = (event: string, data: Record<string, unknown>): RawEvent => ({
  event,
  id: "1",
  data: JSON.stringify(data),
});

test("어시스턴트 델타는 본문과 after를 싣는다", () => {
  const row = rawEventToRow(raw("assistant_text", { after: 3, text: "하이" }));
  assert.deepEqual(row, { after: 3, kind: "assistant_text", text: "하이" });
});

test("도구 호출·결과·승인·큐·감지·종료 6종이 설명 문구로 변환된다", () => {
  const cases: Array<[string, Record<string, unknown>, string]> = [
    ["tool_call", { after: 1, name: "read_file" }, "도구 호출: read_file"],
    ["tool_result", { after: 2, name: "read_file" }, "도구 결과: read_file / "],
    ["approval_request", { after: 3, description: "삭제 확인" }, "승인 요청: 삭제 확인"],
    ["message_queued", { after: 4 }, "지시가 큐에 쌓였습니다."],
    ["message_rejected", { after: 5, reason: "가득 참" }, "큐 거부: 가득 참"],
    ["session_end", { after: 6 }, "세션이 종료되었습니다."],
  ];
  for (const [event, payload, text] of cases) {
    assert.equal(rawEventToRow(raw(event, payload))?.text, text, `${event} 변환`);
  }
});

test("interrupt·감지 이벤트도 행으로 남는다", () => {
  assert.equal(rawEventToRow(raw("turn_interrupted", { after: 7 }))?.text, "실행이 멈췄습니다.");
  assert.equal(
    rawEventToRow(raw("monitor_detected", { after: 8, category: "c", rule: "r" }))?.text,
    "감지: c / r",
  );
});

test("JSON이 망가졌거나 델타 본문이 없으면 행을 만들지 않는다", () => {
  assert.equal(rawEventToRow({ event: "assistant_text", id: "1", data: "{깨진" }), null);
  assert.equal(rawEventToRow(raw("assistant_text", { after: 9 })), null);
});