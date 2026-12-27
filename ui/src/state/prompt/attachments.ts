// 첨부 수집 계층. 드롭·붙여넣기 파일에서 칩 이름을 뽑아 상태기계로 넘긴다.
import { classifyFiles } from "./prompt-state.ts";
import type {
  PromptAttachment,
  PromptAttachmentItem,
  PromptAttachmentReject,
} from "../../types/prompt.types";

const PASTE_ATTACHMENT_NAME = "pasted.png";

/**
 * 붙여넣기 클립보드에서 이미지 파일을 뽑고 바이트를 읽는다.
 *
 * @param items - 클립보드 항목 목록
 * @returns 첨부 입력 목록
 */
export const imageItemsFromClipboard = async (
  items: readonly DataTransferItem[],
): Promise<PromptAttachmentItem[]> => {
  const picked: PromptAttachmentItem[] = [];
  for (const item of items) {
    if (item.kind !== "file" || !item.type.startsWith("image/")) continue;
    const file = item.getAsFile();
    if (file === null) continue;
    const bytes = new Uint8Array(await file.arrayBuffer());
    picked.push({ name: file.name || PASTE_ATTACHMENT_NAME, bytes });
  }
  return picked;
};

/**
 * 드롭 이벤트에서 이미지 파일을 뽑고 바이트를 읽는다.
 *
 * @param files - 드롭된 File 목록
 * @returns 첨부 입력 목록
 */
export const imageItemsFromDrop = async (
  files: readonly File[],
): Promise<PromptAttachmentItem[]> =>
  Promise.all(
    files.map(async (file) => ({ name: file.name, bytes: new Uint8Array(await file.arrayBuffer()) })),
  );

/**
 * 첨부 입력 목록을 통과·거부로 나눈다.
 *
 * @param items - 첨부 입력 목록
 * @returns 통과 첨부와 거부 이유 키
 */
export const collectAttachments = (
  items: readonly PromptAttachmentItem[],
): { accepted: PromptAttachment[]; rejected: PromptAttachmentReject[] } => classifyFiles(items);