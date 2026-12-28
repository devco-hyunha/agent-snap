// 대화 행을 카드·이미지·텍스트로 나누는 순수 변환.
import { getLocale } from "../../constants/locale/index.ts";
import {
  EVENT_APPROVAL_REQUEST,
  EVENT_TOOL_CALL,
  EVENT_TOOL_RESULT,
} from "../../constants/stream.constants.ts";
import { IMAGE_MAX_BYTES } from "../prompt/prompt-state.ts";
import { approvalKindOf } from "./approval-card-logic.ts";
import type {
  ApprovalCardState,
  ToolCardState,
} from "../../types/tool-card.types";
import type { ChatRow } from "../../types/stream.types";

export interface ChatRowView {
  after: number;
  text: string;
  toolCall?: ToolCardState;
  toolResult?: ToolCardState;
  approval?: ApprovalCardState;
  image?: { id: string; name: string; mediaType: string; data: string; overLimit: boolean };
}

/**
 * 대화 행 하나를 카드·이미지·텍스트 표시 재료로 바꾼다.
 *
 * @param row - 대화 행
 * @param onApprove - 승인 회신 동작
 * @param onReject - 거부 회신 동작
 * @returns 표시 재료
 */
export const toChatRowView = (
  row: ChatRow,
  onApprove: () => void,
  onReject: () => void,
): ChatRowView => {
  if (row.kind === EVENT_TOOL_CALL) return { after: row.after, text: row.text, toolCall: toolCardOf(row) };
  if (row.kind === EVENT_TOOL_RESULT)
    return { after: row.after, text: row.text, toolResult: toolCardOf(row) };
  if (row.kind === EVENT_APPROVAL_REQUEST)
    return {
      after: row.after,
      text: row.text,
      approval: approvalCardOf(row, onApprove, onReject),
    };
  if (row.text.startsWith("data:image/"))
    return { after: row.after, text: "", image: imageOf(row) };
  return { after: row.after, text: row.text };
};

const toolCardOf = (row: ChatRow): ToolCardState => {
  const t = getLocale();
  const [name, ...rest] = row.text.split(" / ");
  const marker = t.STREAM_TOOL_ERROR_MARKER.toLowerCase();
  const isError =
    row.meta?.status === "error" ||
    (row.kind === EVENT_TOOL_RESULT &&
      row.meta?.status === undefined &&
      row.text.toLowerCase().includes(marker));
  return {
    id: String(row.after),
    name: name || t.TOOL_DEFAULT_NAME,
    target: row.meta?.target ?? rest.join(" / ").trim(),
    status: row.meta?.status ?? (isError ? "error" : "completed"),
    result: rest.length > 0 ? row.text : undefined,
  };
};

const approvalCardOf = (
  row: ChatRow,
  onApprove: () => void,
  onReject: () => void,
): ApprovalCardState => ({
  id: String(row.after),
  key: row.meta?.approvalKey ?? extractApprovalKey(row.text),
  kind: approvalKindOf(row.text),
  description: row.text,
  state: row.meta?.approvalState ?? "pending",
  onApprove,
  onReject,
});

const escapeRegExp = (value: string): string => value.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");

const extractApprovalKey = (text: string): string => {
  const prefix = getLocale().STREAM_APPROVAL_REQUEST.split("{description}")[0] ?? "";
  if (prefix.length === 0) return "";
  const match = text.match(new RegExp(`${escapeRegExp(prefix)}(.+?) \\(`));
  return match ? match[1] : "";
};

const imageOf = (row: ChatRow) => {
  const t = getLocale();
  const [header, data] = row.text.split(",");
  const mediaType = header?.replace("data:", "").replace(";base64", "") ?? "image/png";
  const encoded = data ?? "";
  return {
    id: String(row.after),
    name: t.IMAGE_ATTACHMENT_LABEL.replace("{after}", String(row.after)),
    mediaType,
    data: encoded,
    // base64 길이의 3/4가 디코드 바이트 수. 5MiB 상한을 넘는지만 판별.
    overLimit: (encoded.length * 3) / 4 > IMAGE_MAX_BYTES,
  };
};