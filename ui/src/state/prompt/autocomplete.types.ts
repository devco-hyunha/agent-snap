// 입력창 슬래시·파일 멘션 자동완성 타입 정본.
import type { LocaleText } from "../../constants/locale/types.ts";

export interface SlashCommandItem {
  readonly command: string;
  readonly descKey: keyof Pick<
    LocaleText,
    "SLASH_DESC_COMPACT" | "SLASH_DESC_PLAN" | "SLASH_DESC_BUILD" | "SLASH_DESC_CLEAR" | "SLASH_DESC_HELP"
  >;
}

export type AutocompleteTrigger =
  | { readonly kind: "slash"; readonly query: string }
  | { readonly kind: "file"; readonly query: string; readonly startIndex: number };
