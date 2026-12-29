// T3 컨텍스트 토큰 게이지 단위 시험.
import assert from "node:assert/strict";
import test from "node:test";
import { computeContextUsage, estimateTokens } from "../src/state/chat/context-gauge.ts";
import type { ChatRow } from "../src/types/stream.types.ts";

const makeRow = (text: string): ChatRow => ({
  after: 1,
  kind: "assistant_text",
  text,
});

test("빈 대화는 0토큰·normal 등급이다", () => {
  const usage = computeContextUsage([], 1000);
  assert.equal(usage.tokens, 0);
  assert.equal(usage.percent, 0);
  assert.equal(usage.level, "normal");
});

test("75% 이상이면 warn, 90% 이상이면 critical 등급으로 분류된다", () => {
  const warnUsage = computeContextUsage([makeRow("a".repeat(2800))], 1000);
  assert.equal(warnUsage.level, "warn");
  const critUsage = computeContextUsage([makeRow("a".repeat(3500))], 1000);
  assert.equal(critUsage.level, "critical");
  assert.ok(estimateTokens("hello") > 0);
});
