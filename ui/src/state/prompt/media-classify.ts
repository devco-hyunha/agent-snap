// 이미지 매직 시그니처 판별·상한 검사·base64 인코딩 유틸
import type {
  PromptAttachment,
  PromptAttachmentItem,
  PromptAttachmentReject,
} from "../../types/prompt.types";

export const IMAGE_MAX_BYTES = 5 * 1024 * 1024;

const MAGIC_PNG = [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a] as const;
const MAGIC_JPEG = [0xff, 0xd8, 0xff] as const;
const MAGIC_GIF = [0x47, 0x49, 0x46, 0x38] as const;
const MAGIC_RIFF = [0x52, 0x49, 0x46, 0x46] as const;
const MAGIC_WEBP = [0x57, 0x45, 0x42, 0x50] as const;
const MAGIC_WEBP_HEAD_LEN = 12;
const BASE64_ALPHABET = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

// 파일 목록의 매직바이트·5MiB 상한 검사 및 통과/거부 분류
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
    accepted.push({ name: file.name, media_type: mediaType, data: toBase64(file.bytes) });
  }
  return { accepted, rejected };
};

// 매직 시그니처 기반 이미지 매체 판별(4형식 지원)
export const detectMediaType = (bytes: Uint8Array): string | null => {
  if (startsWith(bytes, MAGIC_PNG)) return "image/png";
  if (startsWith(bytes, MAGIC_JPEG)) return "image/jpeg";
  if (startsWith(bytes, MAGIC_GIF)) return "image/gif";
  if (isWebp(bytes)) return "image/webp";
  return null;
};

// 바이트 배열의 base64 문자열 인코딩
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
