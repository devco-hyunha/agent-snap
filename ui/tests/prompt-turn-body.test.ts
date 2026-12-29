// 턴 전송 첨부 본문 키 시험. 서버 정본 AttachmentBody의 {name, media_type, data} 열쇠와 대조한다.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createPromptStore } from "../src/state/prompt/prompt.ts";
import type { PromptContext } from "../src/types/prompt.types.ts";

const PNG_HEAD = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

/** send 호출을 기록하는 컨텍스트와 저장소를 조립한다. */
const captureStore = () => {
  const calls: { path: string; body: Record<string, unknown> }[] = [];
  const context: PromptContext = {
    sessionId: () => "s1",
    send: async (path, body) => {
      calls.push({ path, body: body as Record<string, unknown> });
    },
  };
  return { calls, store: createPromptStore(context) };
};

test("첨부 본문 열쇠: turn 전송의 첨부 항목이 서버 정본과 같은 {name, media_type, data}다", async () => {
  const { calls, store } = captureStore();
  store.setText("사진 과제");
  store.addFiles([{ name: "shot.png", bytes: PNG_HEAD }]);
  await store.submit();

  assert.equal(calls.length, 1, "turn_async 요청 한 번만 나간다");
  assert.equal(calls[0]?.path, "/sessions/s1/turn_async");
  assert.equal(typeof calls[0]?.body["client_id"], "string");
  const attachments = calls[0]?.body["attachments"] as Record<string, string>[];
  assert.equal(attachments.length, 1);
  assert.deepEqual(Object.keys(attachments[0] ?? {}).sort(), ["data", "media_type", "name"]);
  assert.equal(attachments[0]?.["name"], "shot.png");
  assert.equal(attachments[0]?.["media_type"], "image/png");
  assert.deepEqual(new Uint8Array(Buffer.from(String(attachments[0]?.["data"]), "base64")), PNG_HEAD);
});

test("첨부 없는 turn 본문: 첨부 열쇠는 빈 목록이고 문장은 prompt에 남는다", async () => {
  const { calls, store } = captureStore();
  store.setText("문자만");
  await store.submit();

  const body = calls[0]?.body;
  assert.equal(calls[0]?.path, "/sessions/s1/turn_async");
  assert.equal(body?.["prompt"], "문자만");
  assert.deepEqual(body?.["attachments"], []);
  assert.equal(typeof body?.["client_id"], "string");
});

test("큐 전송 본문: 실행 중 전송은 {message}만 싣고 첨부는 넣지 않는다", async () => {
  const { calls, store } = captureStore();
  store.applyStreamEvent("assistant_text");
  store.setText("중간 지시");
  store.addFiles([{ name: "shot.png", bytes: PNG_HEAD }]);
  await store.submit();

  assert.equal(calls.length, 1, "큐 경로 한 번만 나간다");
  assert.equal(calls[0]?.path, "/sessions/s1/message");
  assert.deepEqual(calls[0]?.body, { message: "중간 지시" });
});
