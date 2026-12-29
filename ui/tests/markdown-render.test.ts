// 마크다운·코드블록·Thinking·감시 배지 시험. XSS 차단·펜스 닫기·병합을 검증.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  closeUnclosedFence,
  sanitizeMarkdownHtml,
  splitMarkdownBlocks,
} from "../src/state/chat/markdown/render.ts";
import { rawEventToRow } from "../src/state/chat/stream/convert.ts";
import { mergeRow } from "../src/state/chat/stream/merge.ts";
import { toChatRowView } from "../src/state/chat/chat-row-view.ts";

test("닫히지 않은 스트리밍 코드 펜스를 임시로 닫는다", () => {
  const closed = closeUnclosedFence("설명\n```ts\nconst x = 1;");
  assert.equal(closed.endsWith("\n```"), true);
  assert.equal(closeUnclosedFence("```ts\nok\n```"), "```ts\nok\n```");
});

test("마크다운 본문과 코드블록을 분리하고 Rust 코드를 하이라이트한다", () => {
  const blocks = splitMarkdownBlocks("제목\n\n```rust\nfn main() {}\n```\n\n끝");
  assert.equal(blocks.length, 3);
  assert.equal(blocks[0]?.kind, "html");
  assert.equal(blocks[1]?.kind, "code");
  if (blocks[1]?.kind === "code") {
    assert.equal(blocks[1].lang, "rust");
    assert.equal(blocks[1].lineCount, 1);
    assert.ok(blocks[1].highlightedHtml.includes("hljs-keyword"));
  }
  assert.equal(blocks[2]?.kind, "html");
});

test("XSS 벡터(script 태그·onclick·javascript 링크)를 제거한다", () => {
  const cleaned = sanitizeMarkdownHtml(
    '<p onclick="alert(1)">ok</p><script>evil()</script><a href="javascript:alert(2)">x</a>',
  );
  assert.equal(cleaned.includes("<script"), false);
  assert.equal(cleaned.includes("onclick"), false);
  assert.equal(cleaned.includes("javascript:"), false);
});

test("reasoning_text 연속 델타가 한 행으로 병합되고 Thinking 뷰로 변환된다", () => {
  const first = rawEventToRow({
    event: "reasoning_text",
    id: "1",
    data: JSON.stringify({ after: 1, session_id: "s1", text: "먼저 " }),
  });
  const second = rawEventToRow({
    event: "reasoning_text",
    id: "2",
    data: JSON.stringify({ after: 2, session_id: "s1", text: "확인" }),
  });
  assert.ok(first && second);
  const merged = mergeRow([first], second);
  assert.equal(merged.length, 1);
  assert.equal(merged[0]?.text, "먼저 확인");
  const view = toChatRowView(merged[0]!, () => {}, () => {});
  assert.equal(view.reasoning, "먼저 확인");
});

test("monitor_detected 이벤트가 감시 배지 뷰 재료(category·rule)로 변환된다", () => {
  const row = rawEventToRow({
    event: "monitor_detected",
    id: "7",
    data: JSON.stringify({
      after: 7,
      session_id: "s1",
      category: "language_mix",
      rule: "hanja_rule",
    }),
  });
  assert.ok(row);
  const view = toChatRowView(row, () => {}, () => {});
  assert.equal(view.monitor?.category, "language_mix");
  assert.equal(view.monitor?.rule, "hanja_rule");
});
