// 실행 상태 반영 단위 시험. 스트림 이벤트→상태 매김과 승인 회신 경로를 본다.
import { test } from "node:test";
import assert from "node:assert/strict";
import { runStateAfterEvent } from "../src/state/prompt/prompt-state.ts";
import { createPromptStore } from "../src/state/prompt/prompt.ts";
import type { PromptState } from "../src/types/prompt.types.ts";

const baseState = (): PromptState => ({
  text: "",
  attachments: [],
  rejections: [],
  phase: "empty",
  isRunning: false,
  queueCount: 0,
  lastFailed: null,
});

test("매김: assistant_text·tool_call·approval_request는 실행 중으로 바꾼다", () => {
  assert.equal(runStateAfterEvent(baseState(), "assistant_text").isRunning, true);
  assert.equal(runStateAfterEvent(baseState(), "tool_call").isRunning, true);
  assert.equal(runStateAfterEvent(baseState(), "approval_request").isRunning, true);
});

test("매김: message_queued는 큐 개수를 늘리고 session_end는 실행·큐를 함께 초기화한다", () => {
  const queued = runStateAfterEvent(baseState(), "message_queued");
  assert.equal(queued.queueCount, 1);
  assert.equal(queued.isRunning, true);
  const ended = runStateAfterEvent({ ...queued, queueCount: 3 }, "session_end");
  assert.equal(ended.isRunning, false);
  assert.equal(ended.queueCount, 0);
});

test("매김: turn_interrupted는 실행만 풀고 큐 개수는 남긴다", () => {
  const running = { ...baseState(), isRunning: true, queueCount: 2 };
  const interrupted = runStateAfterEvent(running, "turn_interrupted");
  assert.equal(interrupted.isRunning, false);
  assert.equal(interrupted.queueCount, 2);
});

test("매김: tool_result·monitor_detected·message_rejected는 상태를 그대로 둔다", () => {
  const running = { ...baseState(), isRunning: true, queueCount: 1 };
  assert.equal(runStateAfterEvent(running, "tool_result").queueCount, 1);
  assert.equal(runStateAfterEvent(running, "monitor_detected").isRunning, true);
  assert.equal(runStateAfterEvent(running, "message_rejected").isRunning, true);
});

test("store: applyStreamEvent가 실행 상태·큐 개수에 반영되고 resetRunState가 초기화한다", () => {
  const store = createPromptStore({ sessionId: () => "s1", send: async () => undefined });
  store.applyStreamEvent("assistant_text");
  store.applyStreamEvent("message_queued");
  assert.equal(store.state.isRunning, true);
  assert.equal(store.state.queueCount, 1);
  store.resetRunState();
  assert.equal(store.state.isRunning, false);
  assert.equal(store.state.queueCount, 0);
});

test("store: 승인 회신은 서버 정본 경로 /approval/{key}/decision에 결정 값만 보낸다", async () => {
  const calls: { path: string; body: unknown }[] = [];
  const store = createPromptStore({
    sessionId: () => "s1",
    send: async (path, body) => {
      calls.push({ path, body });
    },
  });
  await store.replyApproval("key1", "allow");
  await store.replyApproval("key2", "deny");
  assert.deepEqual(calls, [
    { path: "/approval/key1/decision", body: { decision: "allow" } },
    { path: "/approval/key2/decision", body: { decision: "deny" } },
  ]);
});

test("store: 큐 취소는 정본 경로 DELETE /sessions/{id}/queue/{index}로 나간다", async () => {
  const deleted: string[] = [];
  const store = createPromptStore({
    sessionId: () => "s1",
    send: async () => undefined,
    sendPut: async () => undefined,
    sendDelete: async (path) => {
      deleted.push(path);
    },
  });
  store.updateQueueCount(2);
  await store.cancelQueuedMessage();
  // 큐 마지막 항목은 인덱스 1(개수 2 - 1), 취소 성공 시 queueCount 1 감소.
  assert.deepEqual(deleted, ["/sessions/s1/queue/1"]);
  assert.equal(store.state.queueCount, 1);
  store.updateQueueCount(0);
  await store.cancelQueuedMessage();
  // 큐가 비어 있으면 서버를 부르지 않는다.
  assert.equal(deleted.length, 1);
});

test("store: 세션 ID가 비어 있으면 전송·중지·큐 요청을 보내지 않는다", async () => {
  const sent: string[] = [];
  const store = createPromptStore({
    sessionId: () => "",
    send: async (path) => { sent.push(path); },
    sendPut: async (path) => { sent.push(path); },
    sendDelete: async (path) => { sent.push(path); },
  });
  store.setText("안녕");
  store.updateQueueCount(1);
  await store.submit();
  await store.interrupt();
  await store.updateQueuedMessage("수정");
  await store.cancelQueuedMessage();
  assert.equal(sent.length, 0);
});
