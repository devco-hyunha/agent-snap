// 대화 기본 흐름 시험. 낙관적 사용자 메시지, client_id 치환 중복 방지, 이력 복원을 검증.
import { test } from "node:test";
import assert from "node:assert/strict";
import { rawEventToRow } from "../src/state/chat/stream/convert.ts";
import { historyToRows, mergeRow } from "../src/state/chat/stream/merge.ts";
import { createStreamStore } from "../src/state/chat/stream/index.ts";
import { createPromptStore } from "../src/state/prompt/prompt.ts";
import type { PromptContext } from "../src/types/prompt.types.ts";

test("user_message SSE 이벤트가 본문·clientId·attachmentCount로 변환된다", () => {
  const row = rawEventToRow({
    event: "user_message",
    id: "3",
    data: JSON.stringify({
      after: 3,
      session_id: "s1",
      text: "안녕하세요",
      client_id: "cid-1",
      attachment_count: 2,
    }),
  });
  assert.ok(row);
  assert.equal(row.kind, "user_message");
  assert.equal(row.after, 3);
  assert.equal(row.text, "안녕하세요");
  assert.equal(row.meta?.clientId, "cid-1");
  assert.equal(row.meta?.attachmentCount, 2);
  assert.equal(row.meta?.pending, false);
});

test("서버 user_message가 같은 clientId의 낙관적 행을 중복 없이 치환한다", () => {
  const store = createStreamStore();
  store.pushOptimisticUser("cid-9", "내 질문", 1);
  assert.equal(store.state.rows.length, 1);
  assert.equal(store.state.rows[0]?.meta?.pending, true);
  assert.equal(store.state.lastAfter, 0, "낙관적 행은 SSE 커서를 오염시키지 않는다");

  store.pushRow({
    after: 5,
    kind: "user_message",
    text: "내 질문",
    meta: { clientId: "cid-9", attachmentCount: 1, pending: false, failed: false },
  });
  assert.equal(store.state.rows.length, 1, "중복 행 없이 1개로 치환된다");
  assert.equal(store.state.rows[0]?.after, 5);
  assert.equal(store.state.rows[0]?.meta?.pending, false);
  assert.equal(store.state.lastAfter, 5);
});

test("전송 즉시 입력창을 비우고 낙관적 사용자 메시지와 실행 상태를 켠다", async () => {
  const optimistic: Array<{ clientId: string; text: string }> = [];
  let nudged = 0;
  let resolveSend!: () => void;
  const ctx: PromptContext = {
    sessionId: () => "s1",
    send: () => new Promise<void>((resolve) => { resolveSend = resolve; }),
    sendPut: async () => {},
    sendDelete: async () => {},
    onOptimisticUser: (clientId, text) => optimistic.push({ clientId, text }),
    nudgeStream: () => { nudged += 1; },
  };
  const store = createPromptStore(ctx);
  store.setText("즉시 보이기");
  const pending = store.submit();

  assert.equal(store.state.text, "", "전송 응답 전에 입력창이 즉시 비워진다");
  assert.equal(store.state.isRunning, true, "전송 응답 전에 실행 중 상태가 켜진다");
  assert.equal(optimistic.length, 1);
  assert.equal(optimistic[0]?.text, "즉시 보이기");

  resolveSend();
  await pending;
  assert.equal(nudged, 1, "수락 직후 스트림을 즉시 당겨온다");
});

test("저장된 세션 턴 이력이 user_message → assistant_text 순서로 복원된다", () => {
  const rows = historyToRows([
    { index: 1, input: "첫 질문", output: "첫 답변" },
    { index: 2, input: "둘째 질문", output: "둘째 답변" },
  ]);
  assert.equal(rows.length, 4);
  assert.equal(rows[0]?.kind, "user_message");
  assert.equal(rows[0]?.text, "첫 질문");
  assert.equal(rows[1]?.kind, "assistant_text");
  assert.equal(rows[1]?.text, "첫 답변");
  assert.equal(rows[2]?.kind, "user_message");
  assert.equal(rows[3]?.kind, "assistant_text");

  // 복원된 이력 뒤에 실시간 델타가 붙어도 이력 행과 합쳐지지 않는다.
  const merged = mergeRow(rows, { after: 1, kind: "assistant_text", text: "새 응답" });
  assert.equal(merged.length, 5);
});

test("세션 전환·새로고침 시 라이브 보드와 겹치는 이력 턴은 중복 표시되지 않는다", () => {
  const store = createStreamStore();
  store.pushRow({ after: 1, kind: "user_message", text: "첫 질문" });
  store.pushRow({ after: 2, kind: "assistant_text", text: "첫 답변" });
  store.hydrateHistory([
    { index: 1, input: "첫 질문", output: "첫 답변" },
    { index: 0, input: "이전 질문", output: "이전 답변" },
  ]);
  assert.equal(store.state.rows.length, 4, "겹치는 첫 질문·답변은 중복 없이 1회만 남는다");
  assert.equal(store.state.rows[0]?.text, "이전 질문");
  assert.equal(store.state.rows[2]?.text, "첫 질문");
});

test("이력 복원이 SSE 재생보다 먼저 도착해도 이후 pushRow에서 중복이 제거된다", () => {
  const store = createStreamStore();
  store.hydrateHistory([
    { index: 1, input: "이전 질문", output: "이전 답변" },
    { index: 2, input: "최근 질문", output: "최근 답변" },
  ]);
  store.pushRow({ after: 1, kind: "user_message", text: "최근 질문" });
  store.pushRow({ after: 2, kind: "assistant_text", text: "최근 " });
  store.pushRow({ after: 3, kind: "assistant_text", text: "답변" });
  assert.equal(store.state.rows.length, 4);
  assert.equal(store.state.rows[0]?.text, "이전 질문");
  assert.equal(store.state.rows[2]?.text, "최근 질문");
  assert.equal(store.state.rows[3]?.text, "최근 답변");
});
