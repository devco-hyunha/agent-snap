// 언어 선택. 브라우저 언어에 따라 한국어·영어 문구를 고른다.
import { EN } from "./en/index.ts";
import { KO } from "./ko/index.ts";
import type { LocaleText } from "./locale.ts";

const LOCALE_MAP: Record<string, LocaleText> = { ko: KO, en: EN };

/**
 * 브라우저 언어에 맞는 로케일 텍스트를 반환한다.
 *
 * @returns 선택된 언어의 텍스트 맵
 */
export const getLocale = (): LocaleText => {
  const lang = typeof navigator !== "undefined" ? navigator.language.split("-")[0] : "ko";
  return LOCALE_MAP[lang] ?? KO;
};