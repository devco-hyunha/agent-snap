// 빈 입력 Enter 시 대기 큐 즉시 전달(`/queue/flush`) 단위 시험.
import assert from "node:assert/strict";
import test from "node:test";
import { createPromptStore } from "../src/state/prompt/prompt.ts";

test("큐가 있을 때 빈 입력으로 submit하면 /queue/flush를 호출하고 큐 개수를 0으로 초기화한다", async () => {
  const calls: { path: string; body: unknown }[] = [];
  const store = createPromptStore({
    sessionId: () => "sess-1",
    send: async (path, body) => {
      calls.push({ path, body });
    },
    sendPut: async () => {},
    sendDelete: async () => {},
  });
  store.updateQueueCount(2);
  await store.submit();
  assert.equal(calls.length, 1);
  assert.equal(calls[0].path, "/sessions/sess-1/queue/flush");
  assert.equal(store.state.queueCount, 0);
  assert.equal(store.state.isRunning, true);
});

test("큐가 없을 때 빈 입력으로 submit하면 아무 요청도 보내지 않는다", async () => {
  const calls: string[] = [];
  const store = createPromptStore({
    sessionId: () => "sess-1",
    send: async (path) => {
      calls.push(path);
    },
    sendPut: async () => {},
    sendDelete: async () => {},
  });
  await store.submit();
  assert.equal(calls.length, 0);
});
