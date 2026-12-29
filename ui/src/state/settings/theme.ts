// 테마(다크/라이트) 및 글꼴 크기 로컬 영속·문서 속성 적용.
import { FONT_SCALE_STORAGE_KEY, THEME_STORAGE_KEY } from "../../constants/settings.constants.ts";
import type { FontScale, ThemeMode } from "./theme.types.ts";

export const loadTheme = (): ThemeMode => {
  try {
    return globalThis.localStorage?.getItem(THEME_STORAGE_KEY) === "light" ? "light" : "dark";
  } catch {
    return "dark";
  }
};

export const applyTheme = (mode: ThemeMode): void => {
  if (typeof document !== "undefined") {
    document.documentElement.dataset.theme = mode;
  }
  try {
    globalThis.localStorage?.setItem(THEME_STORAGE_KEY, mode);
  } catch {
    // 저장소 미지원 환경 무시.
  }
};

export const loadFontScale = (): FontScale => {
  try {
    const raw = globalThis.localStorage?.getItem(FONT_SCALE_STORAGE_KEY);
    if (raw === "sm" || raw === "lg") return raw;
    return "md";
  } catch {
    return "md";
  }
};

export const applyFontScale = (scale: FontScale): void => {
  if (typeof document !== "undefined") {
    document.documentElement.dataset.fontScale = scale;
  }
  try {
    globalThis.localStorage?.setItem(FONT_SCALE_STORAGE_KEY, scale);
  } catch {
    // 저장소 미지원 환경 무시.
  }
};

export const initAppearance = (): void => {
  applyTheme(loadTheme());
  applyFontScale(loadFontScale());
};
