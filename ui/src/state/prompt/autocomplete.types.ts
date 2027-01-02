// 입력창 슬래시·다종 멘션 자동완성 타입 정본.
import type { LocaleText } from "../../constants/locale/types.ts";

export type SlashDescKey = keyof Pick<
  LocaleText,
  | "SLASH_DESC_COMPACT"
  | "SLASH_DESC_PLAN"
  | "SLASH_DESC_BUILD"
  | "SLASH_DESC_MODELS"
  | "SLASH_DESC_NEW"
  | "SLASH_DESC_UNDO"
  | "SLASH_DESC_DIFF"
  | "SLASH_DESC_EXPORT"
  | "SLASH_DESC_CLEAR"
  | "SLASH_DESC_HELP"
>;

export interface SlashCommandItem {
  readonly command: string;
  readonly descKey: SlashDescKey;
}

export interface CustomCommandItem {
  readonly command: string;
  readonly description: string;
  readonly content: string;
  readonly source: "project" | "user";
}

export type ContextMentionKind =
  | "file"
  | "folder"
  | "diff"
  | "symbol"
  | "terminal"
  | "rules"
  | "url"
  | "session";

export type AutocompleteTrigger =
  | { readonly kind: "slash"; readonly query: string }
  | {
      readonly kind: "mention";
      readonly query: string;
      readonly startIndex: number;
      readonly endIndex: number;
    };
