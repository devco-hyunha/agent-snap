// 모델 전환·Build/Plan 모드·ko/en 언어 전환 단위 시험.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createPromptStore } from "../src/state/prompt/prompt.ts";
import { getLanguage, getLocale, setLanguage } from "../src/constants/locale/index.ts";
import type { PromptContext } from "../src/types/prompt.types.ts";

test("선택 모델과 Plan 모드가 turn_async 요청 본문에 반영된다", async () => {
  const calls: Array<{ path: string; body: Record<string, unknown> }> = [];
  const ctx: PromptContext = {
    sessionId: () => "s1",
    send: async (path, body) => {
      calls.push({ path, body: body as Record<string, unknown> });
    },
    sendPut: async () => {},
    sendDelete: async () => {},
  };
  const store = createPromptStore(ctx);
  store.setModel("qwen-local");
  store.togglePlanMode();
  store.setText("설계만 해줘");
  await store.submit();

  assert.equal(calls.length, 1);
  assert.equal(calls[0]?.path, "/sessions/s1/turn_async");
  assert.equal(calls[0]?.body["model"], "qwen-local");
  assert.equal(calls[0]?.body["plan_mode"], true);
});

test("setLanguage가 ko와 en 로케일 문구를 즉시 전환한다", () => {
  const prev = getLanguage();
  setLanguage("en");
  assert.equal(getLanguage(), "en");
  assert.equal(getLocale().BTN_SEND, "Send");

  setLanguage("ko");
  assert.equal(getLanguage(), "ko");
  assert.equal(getLocale().BTN_SEND, "전송");

  setLanguage(prev);
});
