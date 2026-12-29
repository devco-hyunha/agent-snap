// 설정 모달 외관 섹션. 다크/라이트 테마와 글꼴 크기 전환을 맡음.
import { createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import {
  applyFontScale,
  applyTheme,
  loadFontScale,
  loadTheme,
} from "../../state/settings/theme.ts";
import type { FontScale, ThemeMode } from "../../state/settings/theme.types.ts";
import { Button } from "../common/button";

export const AppearanceSection = () => {
  const t = getLocale();
  const [theme, setTheme] = createSignal<ThemeMode>(loadTheme());
  const [fontScale, setFontScale] = createSignal<FontScale>(loadFontScale());

  const handleTheme = (next: ThemeMode) => {
    applyTheme(next);
    setTheme(next);
  };

  const handleFontScale = (next: FontScale) => {
    applyFontScale(next);
    setFontScale(next);
  };

  return (
    <>
      <div class="mb-4">
        <p class="mb-1 text-sm text-ink">{t.SETTING_THEME}</p>
        <div class="flex gap-2">
          <Button variant="toggle" selected={theme() === "dark"} class="px-3 py-1 text-xs" onClick={() => handleTheme("dark")}>
            {t.THEME_DARK}
          </Button>
          <Button variant="toggle" selected={theme() === "light"} class="px-3 py-1 text-xs" onClick={() => handleTheme("light")}>
            {t.THEME_LIGHT}
          </Button>
        </div>
      </div>
      <div class="mb-4">
        <p class="mb-1 text-sm text-ink">{t.SETTING_FONT_SIZE}</p>
        <div class="flex gap-2">
          <Button variant="toggle" selected={fontScale() === "sm"} class="px-3 py-1 text-xs" onClick={() => handleFontScale("sm")}>
            {t.FONT_SM}
          </Button>
          <Button variant="toggle" selected={fontScale() === "md"} class="px-3 py-1 text-xs" onClick={() => handleFontScale("md")}>
            {t.FONT_MD}
          </Button>
          <Button variant="toggle" selected={fontScale() === "lg"} class="px-3 py-1 text-xs" onClick={() => handleFontScale("lg")}>
            {t.FONT_LG}
          </Button>
        </div>
      </div>
    </>
  );
};
