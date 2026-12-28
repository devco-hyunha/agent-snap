// 브라우저 탭 표시 판정. 주소 정규화와 표시 모양 고르는 순수 함수만 둔다.
import type { BrowserLoadState, BrowserView } from "../../types/browser.types";

// 스킴이 없는 주소를 https 주소로 바꾼다. 빈 입력은 그대로 빈 문자열로 둔다.
export const normalizeBrowserAddress = (raw: string): string => {
  const trimmed = raw.trim();
  if (trimmed.length === 0) return "";
  if (/^[a-z][a-z0-9+.-]*:\/\//i.test(trimmed)) return trimmed;
  return `https://${trimmed}`;
};

/**
 * 입력 주소와 로드 상태에서 표시할 모양을 고른다. 로드 상한을 넘기면 표시 불가로 본다.
 *
 * @param submitted - 제출된 주소(정규화 전 원문)
 * @param loadState - iframe 로드 상태
 * @returns 표시 모양
 */
export const resolveBrowserView = (
  submitted: string,
  loadState: BrowserLoadState,
): BrowserView => {
  if (submitted.trim().length === 0) return "empty";
  if (loadState === "timeout") return "blocked";
  return "shown";
};