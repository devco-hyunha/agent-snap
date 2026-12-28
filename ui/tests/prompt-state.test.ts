// 입력 상태기계 단위 시험. 상태 전이와 첨부 분류(매직바이트·상한) 동작만 본다.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  classifyFiles,
  detectMediaType,
  phaseOf,
  toBase64,
  withAttachments,
  withSending,
  withText,
  withoutAttachmentAt,
} from "../src/state/prompt/prompt-state.ts";
import { createPromptStore } from "../src/state/prompt/prompt.ts";
import type { PromptState } from "../src/types/prompt.types.ts";

const PNG_HEAD = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

const emptyDraft = (): PromptState => ({
  text: "",
  attachments: [],
  rejections: [],
  phase: "empty",
  isRunning: false,
  queueCount: 0,
});

test("단계: 빈 입력은 empty, 문장 또는 첨부가 있으면 draft", () => {
  assert.equal(phaseOf("", 0), "empty");
  assert.equal(phaseOf("   ", 0), "empty");
  assert.equal(phaseOf("안녕", 0), "draft");
  assert.equal(phaseOf("", 1), "draft");
});

test("전이: 문장 갱신·첨부 추가·칩 제거·전송 중 단계가 순서대로 반영된다", () => {
  let s = withText(emptyDraft(), "hello");
  assert.equal(s.phase, "draft");
  s = withAttachments(s, [{ name: "a.png", media_type: "image/png", data: "AA==" }]);
  assert.equal(s.attachments.length, 1);
  s = withSending(s);
  assert.equal(s.phase, "sending");
  s = withoutAttachmentAt(s, 0);
  assert.equal(s.attachments.length, 0);
  assert.equal(s.phase, "draft");
});

test("보존: 문장 갱신은 첨부 목록과 실행 플래그(실행 중·큐 개수)를 그대로 둔다", () => {
  const base = withText(emptyDraft(), "이전");
  const running = { ...base, isRunning: true, queueCount: 2 };
  const next = withText(running, "새 문장");
  assert.equal(next.text, "새 문장");
  assert.equal(next.isRunning, true);
  assert.equal(next.queueCount, 2);
});

test("보존: 첨부는 기존 첨부에 합쳐지고 실행 플래그가 그대로 남는다", () => {
  const base = { ...withText(emptyDraft(), "문장"), isRunning: true, queueCount: 1 };
  const attached = withAttachments(
    withAttachments(base, [{ name: "a.png", media_type: "image/png", data: "AA==" }]),
    [{ name: "b.png", media_type: "image/png", data: "BB==" }],
  );
  assert.deepEqual(attached.attachments.map((a) => a.name), ["a.png", "b.png"]);
  assert.equal(attached.isRunning, true);
  assert.equal(attached.queueCount, 1);
  const removed = withoutAttachmentAt(attached, 0);
  assert.deepEqual(removed.attachments.map((a) => a.name), ["b.png"]);
  assert.equal(removed.isRunning, true);
  assert.equal(removed.queueCount, 1);
});

test("분류: 매직바이트로 4형식만 통과하고 그 외는 거부된다", () => {
  assert.equal(detectMediaType(PNG_HEAD), "image/png");
  assert.equal(detectMediaType(new Uint8Array([0xff, 0xd8, 0xff])), "image/jpeg");
  assert.equal(detectMediaType(new Uint8Array([0x47, 0x49, 0x46, 0x38])), "image/gif");
  const webp = new Uint8Array(12);
  webp.set([0x52, 0x49, 0x46, 0x46], 0);
  webp.set([0x57, 0x45, 0x42, 0x50], 8);
  assert.equal(detectMediaType(webp), "image/webp");
  const { accepted, rejected } = classifyFiles([{ name: "x.txt", bytes: new Uint8Array([0x61]) }]);
  assert.equal(accepted.length, 0);
  assert.deepEqual(rejected, ["ATTACH_REJECT_UNSUPPORTED"]);
});

test("분류: 5MiB를 넘는 이미지는 상한 거부로 표시된다", () => {
  const big = new Uint8Array(5 * 1024 * 1024 + 1);
  big.set(PNG_HEAD);
  const { accepted, rejected } = classifyFiles([{ name: "big.png", bytes: big }]);
  assert.equal(accepted.length, 0);
  assert.deepEqual(rejected, ["ATTACH_REJECT_OVER_LIMIT"]);
});

test("인코딩: base64는 표준 표기를 낸다", () => {
  assert.equal(toBase64(new Uint8Array([0, 0, 0])), "AAAA");
  assert.equal(toBase64(new Uint8Array([0xff])), "/w==");
});

test("실패 경로: 전송이 실패해도 입력 문장·첨부를 유지하고 작성 단계로 돌아간다", async () => {
  const store = createPromptStore({
    sessionId: () => "s1",
    send: async () => {
      throw new Error("send 실패");
    },
  });
  store.setText("다시 보낼 문장");
  store.addFiles([{ name: "a.png", bytes: PNG_HEAD }]);
  await store.submit();
  assert.equal(store.state.text, "다시 보낼 문장");
  assert.equal(store.state.attachments.length, 1);
  assert.equal(store.state.phase, "draft");
});

test("거부 표시: 정상이 아닌 파일은 거부 이유 키가 상태로 남고 정상 파일과 함께 넣어도 유지된다", () => {
  const store = createPromptStore({
    sessionId: () => "s1",
    send: async () => undefined,
  });
  store.addFiles([
    { name: "ok.png", bytes: PNG_HEAD },
    { name: "x.txt", bytes: new Uint8Array([0x61]) },
  ]);
  assert.equal(store.state.attachments.length, 1);
  assert.deepEqual(store.state.rejections, ["ATTACH_REJECT_UNSUPPORTED"]);
});
