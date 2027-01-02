// 입력창 슬래시(`/`) 및 커서 위치 기반 다종 `@` 멘션 자동완성 순수 로직.
import { SLASH_COMMANDS } from "../../constants/prompt.constants.ts";
import type {
  AutocompleteTrigger,
  CustomCommandItem,
  SlashCommandItem,
} from "./autocomplete.types.ts";

/** 입력 문자열과 커서 위치에서 슬래시 또는 중간 커서 `@` 멘션 트리거 감지. */
export const detectAutocompleteTrigger = (
  text: string,
  cursorPos?: number,
): AutocompleteTrigger | null => {
  const pos = cursorPos === undefined ? text.length : Math.max(0, Math.min(cursorPos, text.length));
  const before = text.slice(0, pos);
  if (before.startsWith("/") && !before.includes(" ") && !before.includes("\n")) {
    return { kind: "slash", query: before.slice(1).toLowerCase() };
  }
  const match = /(^|\s)@([^\s@]*)$/.exec(before);
  if (match) {
    const startIndex = match.index + match[1].length;
    return { kind: "mention", query: match[2].toLowerCase(), startIndex, endIndex: pos };
  }
  return null;
};

/** 쿼리와 일치하는 내장 슬래시 명령 목록 반환. */
export const filterSlashCommands = (query: string): SlashCommandItem[] =>
  SLASH_COMMANDS.filter((item) => item.command.slice(1).toLowerCase().includes(query));

/** 쿼리와 일치하는 커스텀 슬래시 명령 목록 반환. */
export const filterCustomCommands = (
  customs: readonly CustomCommandItem[],
  query: string,
): CustomCommandItem[] =>
  customs.filter(
    (item) =>
      item.command.slice(1).toLowerCase().includes(query) ||
      item.description.toLowerCase().includes(query),
  );

/** 쿼리와 일치하는 파일 경로 목록을 최대 N건까지 반환. */
export const filterFileSuggestions = (
  paths: readonly string[],
  query: string,
  limit = 8,
): string[] => {
  const lower = query.toLowerCase();
  const matched: string[] = [];
  for (const path of paths) {
    if (lower.length === 0 || path.toLowerCase().includes(lower)) {
      matched.push(path);
      if (matched.length >= limit) break;
    }
  }
  return matched;
};

/** `@query` 구간(`startIndex..endIndex`)만 선택한 멘션 토큰으로 치환. */
export const applyFileMention = (
  text: string,
  startIndex: number,
  filePath: string,
  endIndex?: number,
): string => {
  const tail = endIndex === undefined ? "" : text.slice(endIndex);
  const sep = tail.startsWith(" ") || tail.length === 0 ? " " : " ";
  return `${text.slice(0, startIndex)}@${filePath}${sep}${tail.trimStart()}`;
};
