// 도구 카드 단일 병합·인라인 Diff·승인 4지 안전 검사 시험.
import { test } from "node:test";
import assert from "node:assert/strict";
import { rawEventToRow } from "../src/state/chat/stream/convert.ts";
import { mergeRow } from "../src/state/chat/stream/merge.ts";
import { toChatRowView } from "../src/state/chat/chat-row-view.ts";
import { isPatternPersistAllowed } from "../src/state/chat/approval-card-logic.ts";

test("같은 도구의 tool_call과 tool_result가 단일 카드로 병합되고 diff를 유지한다", () => {
  const call = rawEventToRow({
    event: "tool_call",
    id: "1",
    data: JSON.stringify({ after: 1, session_id: "s1", name: "edit_file", tool_name: "edit_file", target: "src/a.ts" }),
  });
  const result = rawEventToRow({
    event: "tool_result",
    id: "2",
    data: JSON.stringify({
      after: 2,
      session_id: "s1",
      name: "edit_file",
      tool_name: "edit_file",
      result: "ok",
      diff: "-old\n+new",
    }),
  });
  assert.ok(call && result);
  const merged = mergeRow([call], result);
  assert.equal(merged.length, 1, "중복 카드 없이 1개로 병합된다");
  const view = toChatRowView(merged[0]!, () => {}, () => {});
  assert.equal(view.toolResult?.name, "edit_file");
  assert.equal(view.toolResult?.target, "src/a.ts");
  assert.equal(view.toolResult?.status, "completed");
  assert.equal(view.toolResult?.diff, "-old\n+new");
});

test("셸 체이닝이나 비밀 조각이 포함된 명령은 영속 패턴 저장이 비활성화된다", () => {
  assert.equal(isPatternPersistAllowed("command-run: cargo test"), true);
  assert.equal(isPatternPersistAllowed("command-run: cargo test && rm -rf /tmp/x"), false);
  assert.equal(isPatternPersistAllowed("command-run: cat .env"), false);
  assert.equal(isPatternPersistAllowed("command-run: echo sk-secret123"), false);
  assert.equal(isPatternPersistAllowed("command-run: ls | grep foo"), false);
});
