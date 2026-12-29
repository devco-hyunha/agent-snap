// 입력 상태기계 순수 전이(텍스트·첨부·단계 계산)
import {
  EVENT_APPROVAL_REQUEST,
  EVENT_ASSISTANT_TEXT,
  EVENT_MESSAGE_QUEUED,
  EVENT_SESSION_END,
  EVENT_TOOL_CALL,
  EVENT_TURN_INTERRUPTED,
} from "../../constants/stream.constants.ts";
import type { ChatRow } from "../../types/stream.types";
import type {
  PromptAttachment,
  PromptPhase,
  PromptState,
} from "../../types/prompt.types";

export {
  IMAGE_MAX_BYTES,
  classifyFiles,
  detectMediaType,
  toBase64,
} from "./media-classify.ts";

// 초안 문장·첨부 개수 기준 다음 단계 계산
export const phaseOf = (text: string, attachmentCount: number): Exclude<PromptPhase, "sending"> =>
  text.trim().length > 0 || attachmentCount > 0 ? "draft" : "empty";

// 초안 문장 갱신 새 상태(실행 플래그 보존)
export const withText = (current: PromptState, text: string): PromptState => ({
  ...current,
  text,
  rejections: [],
  phase: phaseOf(text, current.attachments.length),
});

// 첨부 병합 새 상태(실행 플래그 보존)
export const withAttachments = (current: PromptState, added: PromptAttachment[]): PromptState => {
  const merged = [...current.attachments, ...added];
  return {
    ...current,
    attachments: merged,
    phase: phaseOf(current.text, merged.length),
  };
};

// 지정 인덱스 첨부 칩 제거 새 상태(실행 플래그 보존)
export const withoutAttachmentAt = (current: PromptState, index: number): PromptState => ({
  ...current,
  attachments: current.attachments.filter((_, at) => at !== index),
  rejections: [],
  phase: phaseOf(current.text, current.attachments.length - 1),
});

// 스트림 이벤트 반영 새 상태(실행 상태·큐 개수 전이)
export const runStateAfterEvent = (current: PromptState, event: ChatRow["kind"]): PromptState => {
  switch (event) {
    case EVENT_ASSISTANT_TEXT:
    case EVENT_TOOL_CALL:
    case EVENT_APPROVAL_REQUEST:
      return { ...current, isRunning: true };
    case EVENT_MESSAGE_QUEUED:
      return { ...current, isRunning: true, queueCount: current.queueCount + 1 };
    case EVENT_TURN_INTERRUPTED:
      return { ...current, isRunning: false };
    case EVENT_SESSION_END:
      return { ...current, isRunning: false, queueCount: 0 };
    default:
      return current;
  }
};

// 전송 중 단계 전이
export const withSending = (state: PromptState): PromptState => ({
  ...state,
  phase: "sending",
});
