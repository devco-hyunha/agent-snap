// 설정 UI. 큐 깊이·언어 전환·옵트인 설정을 표시하고 변경한다.
import { createSignal } from "solid-js";
import { Button } from "../common/button";
import {
  getLanguage,
  getLocale,
  setLanguage,
} from "../../constants/locale";
import type { SupportedLanguage } from "../../constants/locale/types.ts";
import { postJson } from "../../services/http.ts";
import type { SettingsStore } from "../../types/settings.types";

export const Settings = (props: { store: SettingsStore }) => {
  const t = getLocale();
  const [lang, setLang] = createSignal<SupportedLanguage>(getLanguage());

  const handleLanguage = async (next: SupportedLanguage) => {
    setLanguage(next);
    setLang(next);
    try {
      await postJson("/settings", {
        queue_depth: props.store.state.queueDepth,
        language: next,
      });
    } catch {
      // 서버 오프라인 시에도 로컬 저장소 전환은 유지한다.
    }
    if (typeof window !== "undefined") window.location.reload();
  };

  return (
    <div class="p-4">
      <h2 class="mb-4 text-lg font-medium text-ink">{t.TITLE_SETTINGS}</h2>

      <div class="mb-4">
        <label class="block text-sm text-ink">
          {t.SETTING_QUEUE_DEPTH}: {props.store.state.queueDepth}
        </label>
        <input
          type="range"
          min="1"
          max="50"
          value={props.store.state.queueDepth}
          onInput={(e) =>
            void props.store.updateQueueDepth(Number((e.target as HTMLInputElement).value))
          }
          class="w-full"
        />
      </div>

      <div class="mb-4">
        <p class="mb-1 text-sm text-ink">{t.SETTING_LANGUAGE}</p>
        <div class="flex gap-2">
          <Button
            variant="toggle"
            selected={lang() === "ko"}
            class="px-3 py-1 text-xs"
            onClick={() => void handleLanguage("ko")}
          >
            한국어
          </Button>
          <Button
            variant="toggle"
            selected={lang() === "en"}
            class="px-3 py-1 text-xs"
            onClick={() => void handleLanguage("en")}
          >
            English
          </Button>
        </div>
      </div>

      <div class="mb-2">
        <Button
          variant="toggle"
          selected={props.store.state.voiceRefine}
          class="px-3 py-1 text-sm"
          onClick={props.store.toggleVoiceRefine}
        >
          {t.SETTING_VOICE_REFINE}: {props.store.state.voiceRefine ? "ON" : "OFF"}
        </Button>
      </div>

      <div class="mb-2">
        <Button
          variant="toggle"
          selected={props.store.state.sleepPrevention}
          class="px-3 py-1 text-sm"
          onClick={props.store.toggleSleepPrevention}
        >
          {t.SETTING_SLEEP_PREVENTION}: {props.store.state.sleepPrevention ? "ON" : "OFF"}
        </Button>
      </div>

      <p class="mt-2 text-xs text-ink-muted">{t.SETTING_SERVER_PERSIST_LATER}</p>
    </div>
  );
};
