// 입력 상태기계 순수 전이. 텍스트·첨부·단계 입력만 받고 네트워크·뷰를 모른다.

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
  PromptAttachmentItem,
  PromptAttachmentReject,
  PromptPhase,
  PromptState,
} from "../../types/prompt.types";

export const IMAGE_MAX_BYTES = 5 * 1024 * 1024;

const MAGIC_PNG = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a] as const;
const MAGIC_JPEG = [0xff, 0xd8, 0xff] as const;
const MAGIC_GIF = [0x47, 0x49, 0x46, 0x38] as const;
const MAGIC_RIFF = [0x52, 0x49, 0x46, 0x46] as const;
const MAGIC_WEBP = [0x57, 0x45, 0x42, 0x50] as const;
const MAGIC_WEBP_HEAD_LEN = 12;

const BASE64_ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/**
 * 단계만 보고 초안 문장·첨부에서 다음 단계를 계산한다. 전송 중은 외부에서 한 번 더 덮어쓴다.
 *
 * @param text - 초안 문장
 * @param attachmentCount - 첨부 개수
 * @returns 비어 있음·작성 단계
 */
export const phaseOf = (text: string, attachmentCount: number): Exclude<PromptPhase, "sending"> =>
  text.trim().length > 0 || attachmentCount > 0 ? "draft" : "empty";

/**
 * 초안 문장을 갱신한 새 상태를 만든다. 실행 플래그는 보존한다.
 *
 * @param current - 현재 입력 상태
 * @param text - 새 초안 문장
 * @returns 새 입력 상태
 */
export const withText = (current: PromptState, text: string): PromptState => ({
  text,
  attachments: current.attachments,
  rejections: [],
  phase: phaseOf(text, current.attachments.length),
  isRunning: current.isRunning,
  queueCount: current.queueCount,
  lastFailed: current.lastFailed,
});

/**
 * 첨부를 기존 목록에 합친 새 상태를 만든다. 실행 플래그는 보존한다.
 *
 * @param current - 현재 입력 상태
 * @param added - 더할 첨부 목록
 * @returns 새 입력 상태
 */
export const withAttachments = (current: PromptState, added: PromptAttachment[]): PromptState => {
  const merged = [...current.attachments, ...added];
  return {
    text: current.text,
    attachments: merged,
    rejections: current.rejections,
    phase: phaseOf(current.text, merged.length),
    isRunning: current.isRunning,
    queueCount: current.queueCount,
    lastFailed: current.lastFailed,
  };
};

/**
 * 인덱스의 칩 하나를 뺀 새 상태를 만든다. 실행 플래그는 보존한다.
 *
 * @param current - 현재 입력 상태
 * @param index - 제거할 인덱스
 * @returns 새 입력 상태
 */
export const withoutAttachmentAt = (current: PromptState, index: number): PromptState => ({
  text: current.text,
  attachments: current.attachments.filter((_, at) => at !== index),
  rejections: [],
  phase: phaseOf(current.text, current.attachments.length - 1),
  isRunning: current.isRunning,
  queueCount: current.queueCount,
  lastFailed: current.lastFailed,
});

/**
 * 스트림 이벤트 하나를 입력 상태에 반영한 새 상태를 만든다.
 * assistant_text·tool_call·approval_request는 실행 중 표시, message_queued는 큐 개수 추가,
 * turn_interrupted는 실행 해제, session_end는 실행 해제와 큐 초기화. 그 밖의 이벤트는 그대로 둔다.
 *
 * @param current - 현재 입력 상태
 * @param event - 받은 스트림 이벤트 이름
 * @returns 새 입력 상태
 */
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

/**
 * 전송 중 단계로 바꾼 새 상태를 만든다.
 *
 * @param state - 현재 입력 상태
 * @returns 전송 중 상태
 */
export const withSending = (state: PromptState): PromptState => ({
  ...state,
  phase: "sending",
});

/**
 * 파일 목록을 통과·거부로 나눈다. 매직바이트·5MiB 상한을 한곳에서 검사.
 *
 * @param files - 드롭·붙여넣기로 받은 파일 목록
 * @returns 통과한 첨부와 거부 이유 키
 */
export const classifyFiles = (
  files: readonly PromptAttachmentItem[],
): { accepted: PromptAttachment[]; rejected: PromptAttachmentReject[] } => {
  const accepted: PromptAttachment[] = [];
  const rejected: PromptAttachmentReject[] = [];
  for (const file of files) {
    const mediaType = detectMediaType(file.bytes);
    if (mediaType === null) {
      rejected.push("ATTACH_REJECT_UNSUPPORTED");
      continue;
    }
    if (file.bytes.length > IMAGE_MAX_BYTES) {
      rejected.push("ATTACH_REJECT_OVER_LIMIT");
      continue;
    }
    // 서버 정본 AttachmentBody 열쇠 모양 {name, media_type, data}을 그대로 쓴다.
    accepted.push({ name: file.name, media_type: mediaType, data: toBase64(file.bytes) });
  }
  return { accepted, rejected };
};

/**
 * 매직 시그니처로 이미지 매체 이름을 판별한다. 4형식만 통과.
 *
 * @param bytes - 파일 원본 바이트
 * @returns 매체 이름 또는 판별 실패(null)
 */
export const detectMediaType = (bytes: Uint8Array): string | null => {
  if (startsWith(bytes, MAGIC_PNG)) return "image/png";
  if (startsWith(bytes, MAGIC_JPEG)) return "image/jpeg";
  if (startsWith(bytes, MAGIC_GIF)) return "image/gif";
  if (isWebp(bytes)) return "image/webp";
  return null;
};

/**
 * 바이트 배열을 base64 문자열로 인코딩한다.
 *
 * @param bytes - 인코딩할 바이트
 * @returns base64 문자열
 */
export const toBase64 = (bytes: Uint8Array): string => {
  let out = "";
  for (let i = 0; i < bytes.length; i += 3) {
    const a = bytes[i] ?? 0;
    const b = bytes[i + 1] ?? 0;
    const c = bytes[i + 2] ?? 0;
    out += BASE64_ALPHABET[a >> 2] ?? "";
    out += BASE64_ALPHABET[((a & 0x03) << 4) | (b >> 4)] ?? "";
    out += i + 1 < bytes.length ? BASE64_ALPHABET[((b & 0x0f) << 2) | (c >> 6)] ?? "" : "=";
    out += i + 2 < bytes.length ? BASE64_ALPHABET[c & 0x3f] ?? "" : "=";
  }
  return out;
};

const startsWith = (bytes: Uint8Array, magic: readonly number[]): boolean =>
  bytes.length >= magic.length && magic.every((value, at) => bytes[at] === value);

const isWebp = (bytes: Uint8Array): boolean =>
  bytes.length >= MAGIC_WEBP_HEAD_LEN &&
  startsWith(bytes, MAGIC_RIFF) &&
  MAGIC_WEBP.every((value, at) => bytes[MAGIC_WEBP_HEAD_LEN - MAGIC_WEBP.length + at] === value);