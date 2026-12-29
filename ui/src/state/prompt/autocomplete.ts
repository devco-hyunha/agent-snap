// 입력창 슬래시(`/`) 및 파일 멘션(`@`) 자동완성 순수 로직.
import { SLASH_COMMANDS } from "../../constants/prompt.constants.ts";
import type { AutocompleteTrigger, SlashCommandItem } from "./autocomplete.types.ts";

/** 입력 문자열에서 슬래시 또는 `@파일` 자동완성 트리거를 감지함. */
export const detectAutocompleteTrigger = (text: string): AutocompleteTrigger | null => {
  if (text.startsWith("/") && !text.includes(" ") && !text.includes("\n")) {
    return { kind: "slash", query: text.slice(1).toLowerCase() };
  }
  const match = /(^|\s)@([^\s@]*)$/.exec(text);
  if (match) {
    const startIndex = match.index + match[1].length;
    return { kind: "file", query: match[2].toLowerCase(), startIndex };
  }
  return null;
};

/** 쿼리와 일치하는 슬래시 명령 목록을 반환함. */
export const filterSlashCommands = (query: string): SlashCommandItem[] =>
  SLASH_COMMANDS.filter((item) => item.command.slice(1).toLowerCase().includes(query));

/** 쿼리와 일치하는 파일 경로 목록을 최대 N건까지 반환함. */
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

/** `@query` 구간을 선택한 파일 경로 멘션으로 치환함. */
export const applyFileMention = (text: string, startIndex: number, filePath: string): string =>
  `${text.slice(0, startIndex)}@${filePath} `;
