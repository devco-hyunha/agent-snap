// 입력창 하단 툴바(컨텍스트 피커·모델 선택·Build/Plan·체크포인트 선택)
import { For, createEffect, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { fetchModels } from "../../services/models.ts";
import type { ModelChoice } from "../../services/types.ts";
import { Button } from "../common/button";
import { CheckpointSelector } from "./checkpoint-selector";
import { ContextPickerPopover } from "./context-picker-popover";
import type { PromptToolbarProps } from "./prompt-toolbar.types.ts";

export const PromptToolbar = (props: PromptToolbarProps) => {
  const t = getLocale();
  const [models, setModels] = createSignal<ModelChoice[]>([]);

  createEffect(
    () => {},
    () => {
      void fetchModels().then(setModels);
    },
  );

  return (
    <div class="flex flex-wrap items-center justify-between gap-2 pt-1 text-xs">
      <div class="flex items-center gap-2">
        <ContextPickerPopover store={props.store} />
        <select
          aria-label={t.ARIA_MODEL_SELECT}
          value={props.store.state.selectedModel ?? ""}
          onChange={(e) => props.store.setModel((e.target as HTMLSelectElement).value)}
          class="rounded-[var(--radius-control)] border border-line bg-surface-raised px-2 py-0.5 text-xs text-ink outline-none"
        >
          <option value="">{t.MODEL_DEFAULT}</option>
          <For each={models()}>
            {(m) => (
              <option value={m.name}>
                {m.name} ({m.endpoint})
              </option>
            )}
          </For>
        </select>
        <Button
          variant="toggle"
          selected={props.store.state.planMode}
          class="px-2 py-0.5 text-xs font-medium"
          onClick={() => props.store.togglePlanMode()}
        >
          {props.store.state.planMode ? t.MODE_PLAN : t.MODE_BUILD}
        </Button>
      </div>
      <CheckpointSelector
        sessionId={props.sessionId}
        store={props.store}
        onHistoryRefresh={props.onHistoryRefresh}
      />
    </div>
  );
};
