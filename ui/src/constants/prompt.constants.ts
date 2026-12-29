// 입력창 슬래시 명령 상수 목록.
import type { SlashCommandItem } from "../state/prompt/autocomplete.types.ts";

export const SLASH_COMMANDS: readonly SlashCommandItem[] = [
  { command: "/compact", descKey: "SLASH_DESC_COMPACT" },
  { command: "/plan", descKey: "SLASH_DESC_PLAN" },
  { command: "/build", descKey: "SLASH_DESC_BUILD" },
  { command: "/clear", descKey: "SLASH_DESC_CLEAR" },
  { command: "/help", descKey: "SLASH_DESC_HELP" },
];
