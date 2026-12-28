// 대화 행 뷰 변환 시험. 카드·이미지·텍스트 분기가 한곳에서 옳게 나뉘는지 본다.
import { test } from "node:test";
import assert from "node:assert/strict";
import { toChatRowView } from "../src/state/chat/chat-row-view.ts";
import type { ChatRow } from "../src/types/stream.types";

const row = (kind: ChatRow["kind"], text: string): ChatRow => ({ after: 1, kind, text });

test("도구 호출 행은 completed 카드 재료로 나뉜다", () => {
  const view = toChatRowView(row("tool_call", "read_file / a.txt"), () => {}, () => {});
  assert.equal(view.toolCall?.name, "read_file");
  assert.equal(view.toolCall?.status, "completed");
});

test("도구 결과 행은 에러 문구가 있으면 error 카드 재료로 나뉜다", () => {
  const view = toChatRowView(row("tool_result", "read_file / 에러: 없음"), () => {}, () => {});
  assert.equal(view.toolResult?.status, "error");
});

test("승인 행은 카드 재료, base64 이미지는 이미지 재료로 나뉜다", () => {
  const approval = toChatRowView(row("approval_request", "삭제 확인"), () => {}, () => {});
  assert.equal(approval.approval?.description, "삭제 확인");
  const image = toChatRowView(row("assistant_text", "data:image/png,AAAA"), () => {}, () => {});
  assert.equal(image.image?.mediaType, "image/png");
  assert.equal(image.text, "");
});