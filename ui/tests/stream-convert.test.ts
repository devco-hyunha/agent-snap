// 변환 시험. 서버 이벤트 9종 정본이 로케일 문구 기반 대화 행으로 바뀌는지 검증.
import { test } from "node:test";
import assert from "node:assert/strict";
import { getLocale } from "../src/constants/locale/index.ts";
import { KO } from "../src/constants/locale/ko/index.ts";
import { EN } from "../src/constants/locale/en/index.ts";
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

test("도구 호출·결과·승인·큐·감지·종료 6종이 현재 로케일 설명 문구로 변환된다", () => {
  const t = getLocale();
  const cases: Array<[string, Record<string, unknown>, string]> = [
    ["tool_call", { after: 1, name: "read_file" }, t.STREAM_TOOL_CALL.replace("{name}", "read_file")],
    [
      "tool_result",
      { after: 2, name: "read_file" },
      t.STREAM_TOOL_RESULT.replace("{name}", "read_file").replace("{result}", ""),
    ],
    [
      "approval_request",
      { after: 3, description: "삭제 확인" },
      t.STREAM_APPROVAL_REQUEST.replace("{description}", "삭제 확인"),
    ],
    ["message_queued", { after: 4 }, t.STREAM_MESSAGE_QUEUED],
    [
      "message_rejected",
      { after: 5, reason: "가득 참" },
      t.STREAM_MESSAGE_REJECTED.replace("{reason}", "가득 참"),
    ],
    ["session_end", { after: 6 }, t.STREAM_SESSION_END],
  ];
  for (const [event, payload, text] of cases) {
    assert.equal(rawEventToRow(raw(event, payload))?.text, text, `${event} 변환`);
  }
});

test("interrupt·감지 이벤트도 현재 로케일 행으로 남는다", () => {
  const t = getLocale();
  assert.equal(rawEventToRow(raw("turn_interrupted", { after: 7 }))?.text, t.STREAM_TURN_INTERRUPTED);
  assert.equal(
    rawEventToRow(raw("monitor_detected", { after: 8, category: "c", rule: "r" }))?.text,
    t.STREAM_MONITOR_DETECTED.replace("{category}", "c").replace("{rule}", "r"),
  );
});

test("ko와 en 스트림·팔레트·터미널 로케일 키가 모두 비어 있지 않다", () => {
  const keys = [
    "STREAM_TOOL_CALL",
    "STREAM_TOOL_RESULT",
    "STREAM_APPROVAL_REQUEST",
    "STREAM_TURN_INTERRUPTED",
    "STREAM_MESSAGE_QUEUED",
    "STREAM_MESSAGE_REJECTED",
    "STREAM_MONITOR_DETECTED",
    "STREAM_SESSION_END",
    "PALETTE_TOGGLE_LEFT",
    "PALETTE_TOGGLE_RIGHT",
    "PALETTE_NEW_SESSION",
    "PALETTE_OPEN_SETTINGS",
    "ARIA_TERMINAL",
  ] as const;
  for (const key of keys) {
    assert.ok(KO[key].length > 0, `KO.${key}`);
    assert.ok(EN[key].length > 0, `EN.${key}`);
  }
});

test("JSON이 망가졌거나 델타 본문이 없으면 행을 만들지 않는다", () => {
  assert.equal(rawEventToRow({ event: "assistant_text", id: "1", data: "{깨진" }), null);
  assert.equal(rawEventToRow(raw("assistant_text", { after: 9 })), null);
});