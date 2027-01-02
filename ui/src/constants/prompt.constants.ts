// 입력창 슬래시 명령 및 다종 `@` 컨텍스트 종류 상수 목록.
import type { ContextMentionKind, SlashCommandItem } from "../state/prompt/autocomplete.types.ts";

export const SLASH_COMMANDS: readonly SlashCommandItem[] = [
  { command: "/compact", descKey: "SLASH_DESC_COMPACT" },
  { command: "/plan", descKey: "SLASH_DESC_PLAN" },
  { command: "/build", descKey: "SLASH_DESC_BUILD" },
  { command: "/models", descKey: "SLASH_DESC_MODELS" },
  { command: "/new", descKey: "SLASH_DESC_NEW" },
  { command: "/undo", descKey: "SLASH_DESC_UNDO" },
  { command: "/diff", descKey: "SLASH_DESC_DIFF" },
  { command: "/export", descKey: "SLASH_DESC_EXPORT" },
  { command: "/clear", descKey: "SLASH_DESC_CLEAR" },
  { command: "/help", descKey: "SLASH_DESC_HELP" },
];

export const CONTEXT_MENTION_KINDS: readonly ContextMentionKind[] = [
  "file",
  "folder",
  "diff",
  "symbol",
  "terminal",
  "rules",
  "url",
  "session",
];

export const PROMPT_HISTORY_MAX = 50;
export const PASTE_SNIPPET_MIN_LINES = 15;
