// 언어 선택 정본. localStorage/명시 전환 우선, 없으면 브라우저 언어로 한국어·영어를 고른다.
import { EN } from "./en/index.ts";
import { KO } from "./ko/index.ts";
import type { LocaleText, SupportedLanguage } from "./types.ts";

const STORAGE_KEY = "snap.ui.language";
const LOCALE_MAP: Record<SupportedLanguage, LocaleText> = { ko: KO, en: EN };

let currentLanguage: SupportedLanguage | null = null;

/** 현재 활성 언어 코드("ko" | "en")를 반환한다. */
export const getLanguage = (): SupportedLanguage => {
  if (currentLanguage !== null) return currentLanguage;
  if (typeof localStorage !== "undefined") {
    const saved = localStorage.getItem(STORAGE_KEY);
    if (saved === "ko" || saved === "en") return saved;
  }
  const browser = typeof navigator !== "undefined" ? navigator.language.split("-")[0] : "ko";
  return browser === "en" ? "en" : "ko";
};

/** 활성 언어를 변경하고 브라우저 저장소에 영속화한다. */
export const setLanguage = (lang: SupportedLanguage): void => {
  currentLanguage = lang;
  if (typeof localStorage !== "undefined") {
    localStorage.setItem(STORAGE_KEY, lang);
  }
};

/** 현재 선택된 언어의 로케일 텍스트 맵을 반환한다. */
export const getLocale = (): LocaleText => LOCALE_MAP[getLanguage()] ?? KO;
