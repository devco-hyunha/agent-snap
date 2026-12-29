// SSE 원시 이벤트 → 대화 행 변환. after 번호를 순서 권위로 씀.
import { getLocale } from "../../../constants/locale/index.ts";
import {
  AFTER_FIELD,
  EVENT_APPROVAL_REQUEST,
  EVENT_ASSISTANT_TEXT,
  EVENT_REASONING_TEXT,
  EVENT_USER_MESSAGE,
  EVENT_MESSAGE_QUEUED,
  EVENT_MESSAGE_REJECTED,
  EVENT_MONITOR_DETECTED,
  EVENT_SESSION_END,
  EVENT_TOOL_CALL,
  EVENT_TOOL_RESULT,
  EVENT_TURN_INTERRUPTED,
} from "../../../constants/stream.constants.ts";
import type { StreamEventName, EventPayload, ChatRow, RowMeta } from "../../../types/stream.types";
import type { EventConverter, EventDescriber } from "../../../types/stream-function.types.ts";

/**
 * 원시 SSE 이벤트를 대화 행으로 변환함.
 *
 * @param raw - 원시 이벤트
 * @returns 변환된 행 또는 변환 실패 시 null
 */
export const rawEventToRow: EventConverter = (raw) => {
  let payload: EventPayload;
  try {
    payload = JSON.parse(raw.data) as EventPayload;
  } catch {
    return null;
  }
  const after = typeof payload[AFTER_FIELD] === "number" ? payload[AFTER_FIELD] : 0;
  const name = raw.event as StreamEventName;
  const text = describeEvent(name, payload);
  if (!text && (name === EVENT_ASSISTANT_TEXT || name === EVENT_REASONING_TEXT) && !imageDataOf(payload)) return null;
  const row: ChatRow = { after, kind: name, text: text || imageDataOf(payload) };
  const meta = rowMetaOf(name, payload);
  return meta ? { ...row, meta } : row;
};

/**
 * 이벤트 이름과 페이로드를 사람이 읽을 수 있는 설명 문자열로 변환함.
 *
 * @param name - 이벤트 이름
 * @param p - 이벤트 페이로드
 * @returns 설명 문자열
 */
const describeEvent: EventDescriber = (name, p) => {
  const t = getLocale();
  switch (name) {
    case EVENT_USER_MESSAGE:
      return typeof p.text === "string" ? p.text : "";
    case EVENT_REASONING_TEXT:
      return typeof p.text === "string" ? p.text : "";
    case EVENT_ASSISTANT_TEXT:
      return typeof p.text === "string" ? p.text : "";
    case EVENT_TOOL_CALL:
      return t.STREAM_TOOL_CALL.replace("{name}", String(p.name ?? ""));
    case EVENT_TOOL_RESULT:
      return t.STREAM_TOOL_RESULT
        .replace("{name}", String(p.name ?? ""))
        .replace("{result}", String(p.result ?? ""));
    case EVENT_APPROVAL_REQUEST:
      return t.STREAM_APPROVAL_REQUEST.replace("{description}", String(p.description ?? ""));
    case EVENT_TURN_INTERRUPTED:
      return t.STREAM_TURN_INTERRUPTED;
    case EVENT_MESSAGE_QUEUED:
      return t.STREAM_MESSAGE_QUEUED;
    case EVENT_MESSAGE_REJECTED:
      return t.STREAM_MESSAGE_REJECTED.replace("{reason}", String(p.reason ?? ""));
    case EVENT_MONITOR_DETECTED:
      return t.STREAM_MONITOR_DETECTED
        .replace("{category}", String(p.category ?? ""))
        .replace("{rule}", String(p.rule ?? ""));
    case EVENT_SESSION_END:
      return t.STREAM_SESSION_END;
    default:
      return rawEventToRowFallback(p);
  }
};

/**
 * 이벤트 페이로드에서 카드 재료를 분리함. 문자열 파싱 대신 정본 필드로 전달함.
 *
 * @param name - 이벤트 이름
 * @param p - 이벤트 페이로드
 * @returns 카드 재료 또는 없음
 */
const rowMetaOf = (name: StreamEventName, p: EventPayload): RowMeta | undefined => {
  if (name === EVENT_USER_MESSAGE) {
    const clientId = typeof p.client_id === "string" ? p.client_id : undefined;
    const attachmentCount = typeof p.attachment_count === "number" ? p.attachment_count : 0;
    return { clientId, attachmentCount, pending: false, failed: false };
  }
  if (name === EVENT_APPROVAL_REQUEST && typeof p.key === "string") {
    return { approvalKey: p.key };
  }
  if (name === EVENT_TOOL_CALL) {
    const toolName = typeof p.tool_name === "string" ? p.tool_name : String(p.name ?? "");
    const target = typeof p.target === "string" ? p.target : "";
    const callId = typeof p.call_id === "string" ? p.call_id : undefined;
    return { callId, toolName, target, status: "loading" };
  }
  if (name === EVENT_TOOL_RESULT) {
    const toolName = typeof p.tool_name === "string" ? p.tool_name : String(p.name ?? "");
    const target = typeof p.target === "string" ? p.target : "";
    const callId = typeof p.call_id === "string" ? p.call_id : undefined;
    const durationMs = typeof p.duration_ms === "number" ? p.duration_ms : undefined;
    const isError = p.is_error === true || p.error !== undefined || p.status === "error";
    const resultText = typeof p.result === "string" ? p.result : undefined;
    const diff = typeof p.diff === "string" ? p.diff : undefined;
    return { callId, durationMs, toolName, target, status: isError ? "error" : "completed", resultText, diff };
  }
  if (name === EVENT_MONITOR_DETECTED) {
    return {
      category: typeof p.category === "string" ? p.category : "",
      rule: typeof p.rule === "string" ? p.rule : "",
    };
  }
  return undefined;
};

/**
 * 페이로드에서 data URI 이미지 데이터를 찾음.
 *
 * @param p - 이벤트 페이로드
 * @returns data URI 문자열 또는 빈 문자열
 */
const imageDataOf = (p: EventPayload): string => {
  for (const field of ["text", "data", "image"] as const) {
    const value = p[field];
    if (typeof value === "string" && value.startsWith("data:image/")) return value;
  }
  return "";
};

/**
 * 이벤트 설명 기본값. after가 존재하면 빈 문자열을 반환.
 *
 * @param p - 이벤트 페이로드
 * @returns 설명 기본값
 */
const rawEventToRowFallback = (p: EventPayload): string => {
  const after = p[AFTER_FIELD];
  return after !== undefined ? "" : "";
};