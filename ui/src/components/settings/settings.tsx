// 설정 모달(탭: 일반·모델/엔드포인트·API 키·규칙·승인 패턴·단축키)
import { For, Show, createSignal } from "solid-js";
import { Button } from "../common/button";
import { getLanguage, getLocale, setLanguage } from "../../constants/locale";
import type { SupportedLanguage } from "../../constants/locale/types.ts";
import { postJson } from "../../services/http.ts";
import type { SettingsStore, SettingsTab } from "../../types/settings.types";
import { AppearanceSection } from "./appearance-section";
import { SettingsKeysTab } from "./settings-keys-tab";
import { SettingsModelsTab } from "./settings-models-tab";
import { SettingsPatternsTab } from "./settings-patterns-tab";
import { SettingsRulesTab } from "./settings-rules-tab";

const TABS: readonly SettingsTab[] = ["general", "models", "keys", "rules", "patterns", "shortcuts"];

export const Settings = (props: { store: SettingsStore }) => {
  const t = getLocale();
  const [tab, setTab] = createSignal<SettingsTab>("general");
  const [lang, setLang] = createSignal<SupportedLanguage>(getLanguage());

  const tabLabel = (id: SettingsTab): string => {
    const map: Record<SettingsTab, string> = {
      general: t.SETTINGS_TAB_GENERAL,
      models: t.SETTINGS_TAB_MODELS,
      keys: t.SETTINGS_TAB_KEYS,
      rules: t.SETTINGS_TAB_RULES,
      patterns: t.SETTINGS_TAB_PATTERNS,
      shortcuts: t.SETTINGS_TAB_SHORTCUTS,
    };
    return map[id];
  };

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
    <div class="w-[540px] max-w-[90vw] p-4">
      <h2 class="mb-3 text-lg font-medium text-ink">{t.TITLE_SETTINGS}</h2>
      <div class="mb-3 flex flex-wrap gap-1 border-b border-line pb-2">
        <For each={TABS}>
          {(id) => (
            <button
              type="button"
              class={`rounded px-2 py-1 text-xs ${
                tab() === id ? "bg-accent text-white" : "bg-surface-raised text-ink-soft hover:text-ink"
              }`}
              onClick={() => setTab(id)}
            >
              {tabLabel(id)}
            </button>
          )}
        </For>
      </div>

      <Show when={tab() === "general"}>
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
        <div class="mb-4 space-y-2 border-t border-line pt-3">
          <div class="flex items-center justify-between gap-2">
            <span class="text-xs font-medium text-ink-muted">{t.SETTING_SLEEP_PREVENT}</span>
            <Show when={!props.store.state.sleepPreventSupported}>
              <span class="rounded bg-surface-raised px-1.5 py-0.5 text-[11px] text-ink-muted">
                {t.SETTING_SLEEP_UNSUPPORTED}
              </span>
            </Show>
          </div>
          <Button
            variant="toggle"
            selected={props.store.state.sleepPrevention}
            class="px-3 py-1 text-xs"
            onClick={props.store.toggleSleepPrevention}
          >
            {t.SETTING_SLEEP_PREVENT}: {props.store.state.sleepPrevention ? "ON" : "OFF"}
          </Button>
        </div>
      </Show>

      <Show when={tab() === "models"}>
        <SettingsModelsTab />
      </Show>
      <Show when={tab() === "keys"}>
        <SettingsKeysTab />
      </Show>
      <Show when={tab() === "rules"}>
        <SettingsRulesTab />
      </Show>
      <Show when={tab() === "patterns"}>
        <SettingsPatternsTab />
      </Show>
      <Show when={tab() === "shortcuts"}>
        <ul class="flex flex-col gap-1.5 text-xs">
          <li class="flex justify-between"><span class="text-ink-soft">{t.SHORTCUT_NEW_SESSION}</span><kbd class="font-mono">Ctrl + N</kbd></li>
          <li class="flex justify-between"><span class="text-ink-soft">{t.SHORTCUT_OPEN_SETTINGS}</span><kbd class="font-mono">Ctrl + ,</kbd></li>
          <li class="flex justify-between"><span class="text-ink-soft">{t.SHORTCUT_INTERRUPT}</span><kbd class="font-mono">Esc</kbd></li>
          <li class="flex justify-between"><span class="text-ink-soft">{t.SHORTCUT_PANEL_TABS}</span><kbd class="font-mono">Ctrl + 1~5</kbd></li>
          <li class="flex justify-between"><span class="text-ink-soft">{t.SHORTCUT_QUICK_OPEN}</span><kbd class="font-mono">Ctrl + P</kbd></li>
          <li class="flex justify-between"><span class="text-ink-soft">{t.SHORTCUT_PALETTE}</span><kbd class="font-mono">Ctrl + Shift + P</kbd></li>
          <li class="flex justify-between"><span class="text-ink-soft">{t.SHORTCUT_SEARCH_CHAT}</span><kbd class="font-mono">Ctrl + F</kbd></li>
          <li class="flex justify-between"><span class="text-ink-soft">{t.SHORTCUT_HELP}</span><kbd class="font-mono">Ctrl + /</kbd></li>
        </ul>
      </Show>
    </div>
  );
};
