// 사이드 채팅 store 시험. 로드, 전송 건너뛰기, 응답 반영을 확인한다.
import { test } from "node:test";
import assert from "node:assert/strict";
import { createSideChatStore } from "../src/state/side-chat/side-chat.ts";
import type { SideChatResponse } from "../src/types/side-chat.types.ts";

const response = (messages: SideChatResponse["messages"]): SideChatResponse => ({ messages });

const message = (role: SideChatResponse["messages"][number]["role"], content: string) => ({
  role,
  content,
  at: 1_700_000_000,
});

test("refresh: 서버 사이드 메시지 목록을 상태에 채운다", async () => {
  const store = createSideChatStore({
    list: async () => response([message("user", "곁길 질문")]),
    send: async () => response([]),
  });

  await store.refresh("s1");

  assert.equal(store.state.messages.length, 1);
  assert.equal(store.state.messages[0]?.content, "곁길 질문");
});

test("send: 빈 문장은 보내지 않고 채운 문장은 서비스로 보낸다", async () => {
  const sent: Array<[string, string]> = [];
  const store = createSideChatStore({
    list: async () => response([]),
    send: async (sessionId, text) => {
      sent.push([sessionId, text]);
      return response([message("user", text)]);
    },
  });

  await store.send("s1", "   ");
  assert.equal(sent.length, 0);
  await store.send("s1", "확인 필요");
  assert.deepEqual(sent, [["s1", "확인 필요"]]);
  assert.equal(store.state.messages[0]?.content, "확인 필요");
});

test("send: 전송 중에는 sending 표시가 켜지고 끝나면 꺼진다", async () => {
  const store = createSideChatStore({
    list: async () => response([]),
    send: async () => {
      assert.equal(store.state.sending, true);
      return response([message("assistant", "알겠습니다")]);
    },
  });

  await store.send("s1", "질문");

  assert.equal(store.state.sending, false);
});