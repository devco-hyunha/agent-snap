// 설정 UI(큐 깊이·언어·외관·옵트인 설정)
import { createSignal } from "solid-js";
import { Button } from "../common/button";
import { getLanguage, getLocale, setLanguage } from "../../constants/locale";
import type { SupportedLanguage } from "../../constants/locale/types.ts";
import { postJson } from "../../services/http.ts";
import type { SettingsStore } from "../../types/settings.types";
import { AppearanceSection } from "./appearance-section";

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
      // 서버 오프라인 시 로컬 저장소 전환 유지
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
          <Button variant="toggle" selected={lang() === "ko"} class="px-3 py-1 text-xs" onClick={() => void handleLanguage("ko")}>
            한국어
          </Button>
          <Button variant="toggle" selected={lang() === "en"} class="px-3 py-1 text-xs" onClick={() => void handleLanguage("en")}>
            English
          </Button>
        </div>
      </div>
      <AppearanceSection />
      <div class="mb-4 space-y-2 border-t border-line pt-3">
        <p class="text-xs font-medium text-ink-muted">{t.SETTING_TOOL_GROUPS}</p>
        <div class="flex flex-wrap gap-2">
          <Button variant="toggle" selected={props.store.state.enableSymbolTools} class="px-3 py-1 text-xs" onClick={props.store.toggleSymbolTools}>
            {t.SETTING_TOOL_SYMBOL}: {props.store.state.enableSymbolTools ? "ON" : "OFF"}
          </Button>
          <Button variant="toggle" selected={props.store.state.enableWebTools} class="px-3 py-1 text-xs" onClick={props.store.toggleWebTools}>
            {t.SETTING_TOOL_WEB}: {props.store.state.enableWebTools ? "ON" : "OFF"}
          </Button>
          <Button variant="toggle" selected={props.store.state.enableExecuteTool} class="px-3 py-1 text-xs" onClick={props.store.toggleExecuteTool}>
            {t.SETTING_TOOL_EXECUTE}: {props.store.state.enableExecuteTool ? "ON" : "OFF"}
          </Button>
        </div>
      </div>
      <div class="mb-4 space-y-2 border-t border-line pt-3">
        <p class="text-xs font-medium text-ink-muted">{t.SETTING_MONITOR_MODE}</p>
        <div class="flex gap-2">
          <Button variant="toggle" selected={props.store.state.monitorMode === "off"} class="px-3 py-1 text-xs" onClick={() => props.store.setMonitorMode("off")}>
            {t.MONITOR_MODE_OFF}
          </Button>
          <Button variant="toggle" selected={props.store.state.monitorMode === "detect_only"} class="px-3 py-1 text-xs" onClick={() => props.store.setMonitorMode("detect_only")}>
            {t.MONITOR_MODE_DETECT_ONLY}
          </Button>
          <Button variant="toggle" selected={props.store.state.monitorMode === "correct"} class="px-3 py-1 text-xs" onClick={() => props.store.setMonitorMode("correct")}>
            {t.MONITOR_MODE_CORRECT}
          </Button>
        </div>
      </div>
      <div class="mb-2">
        <Button variant="toggle" selected={props.store.state.voiceRefine} class="px-3 py-1 text-sm" onClick={props.store.toggleVoiceRefine}>
          {t.SETTING_VOICE_REFINE}: {props.store.state.voiceRefine ? "ON" : "OFF"}
        </Button>
      </div>
      <div class="mb-2">
        <Button variant="toggle" selected={props.store.state.sleepPrevention} class="px-3 py-1 text-sm" onClick={props.store.toggleSleepPrevention}>
          {t.SETTING_SLEEP_PREVENTION}: {props.store.state.sleepPrevention ? "ON" : "OFF"}
        </Button>
      </div>
      <p class="mt-2 text-xs text-ink-muted">{t.SETTING_SERVER_PERSIST_LATER}</p>
    </div>
  );
};
