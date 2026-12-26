// 설정 UI. 큐 깊이와 옵트인 설정을 표시하고 변경한다.
import { Button } from "@kobalte/core/button";
import { getLocale } from "../../constants/locale";
import type { SettingsStore } from "../../types/settings.types";

export const Settings = (props: { store: SettingsStore }) => {
  const t = getLocale();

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

      <div class="mb-2">
        <Button
          class={`rounded border border-line px-3 py-1 text-sm text-ink ${
            props.store.state.voiceRefine ? "bg-blue-600 text-white" : ""
          }`}
          onClick={props.store.toggleVoiceRefine}
        >
          {t.SETTING_VOICE_REFINE}: {props.store.state.voiceRefine ? "ON" : "OFF"}
        </Button>
      </div>

      <div>
        <Button
          class={`rounded border border-line px-3 py-1 text-sm text-ink ${
            props.store.state.sleepPrevention ? "bg-blue-600 text-white" : ""
          }`}
          onClick={props.store.toggleSleepPrevention}
        >
          {t.SETTING_SLEEP_PREVENTION}: {props.store.state.sleepPrevention ? "ON" : "OFF"}
        </Button>
      </div>
    </div>
  );
};