// 체크포인트 타임라인 선택 및 복원 컨트롤.
import { For, Show, createEffect, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { fetchCheckpoints, restoreCheckpoint } from "../../services/checkpoint.ts";
import type { CheckpointMode, CheckpointSummaryItem } from "../../services/types.ts";
import { useToast } from "../../state/toast/toast.ts";
import { Button } from "../common/button";
import type { CheckpointSelectorProps } from "./checkpoint-selector.types.ts";

export const CheckpointSelector = (props: CheckpointSelectorProps) => {
  const t = getLocale();
  const toast = useToast();
  const [items, setItems] = createSignal<CheckpointSummaryItem[]>([]);
  const [selectedTurn, setSelectedTurn] = createSignal<string>("");
  const [mode, setMode] = createSignal<CheckpointMode>("both");

  createEffect(
    () => props.sessionId ?? "",
    (sid) => {
      if (sid.length === 0) { setItems([]); return; }
      void fetchCheckpoints(sid).then(setItems);
    },
  );

  const handleRestore = async () => {
    const sid = props.sessionId ?? "";
    if (sid.length === 0) return;
    try {
      const result = await restoreCheckpoint(sid, mode());
      if (result.restored_prompt && result.restored_prompt.length > 0) {
        props.store.setText(result.restored_prompt);
      }
      if (result.conversation_restored) props.onHistoryRefresh?.();
      void fetchCheckpoints(sid).then(setItems);
      toast.showInfo(t.CHECKPOINT_RESTORED);
    } catch {
      toast.showError(t.CHECKPOINT_FAILED);
    }
  };

  return (
    <Show when={props.sessionId && props.sessionId.length > 0 && !props.store.state.isRunning}>
      <div class="flex items-center gap-1">
        <Show when={items().length > 0}>
          <select
            aria-label={t.CHECKPOINT_LIST_LABEL}
            value={selectedTurn()}
            onChange={(e) => setSelectedTurn((e.target as HTMLSelectElement).value)}
            class="max-w-[140px] truncate rounded-[var(--radius-control)] border border-line bg-surface-raised px-1.5 py-0.5 text-[11px] text-ink-soft outline-none"
          >
            <option value="">{t.CHECKPOINT_LATEST}</option>
            <For each={items()}>
              {(cp) => (
                <option value={String(cp.index)}>
                  #{cp.index} {cp.prompt_preview}
                </option>
              )}
            </For>
          </select>
        </Show>
        <select
          value={mode()}
          onChange={(e) => setMode((e.target as HTMLSelectElement).value as CheckpointMode)}
          class="rounded-[var(--radius-control)] border border-line bg-surface-raised px-1.5 py-0.5 text-[11px] text-ink-soft outline-none"
        >
          <option value="both">{t.CHECKPOINT_MODE_BOTH}</option>
          <option value="code">{t.CHECKPOINT_MODE_CODE}</option>
          <option value="conversation">{t.CHECKPOINT_MODE_CONVERSATION}</option>
        </select>
        <Button variant="chip" class="text-ink-soft" onClick={() => void handleRestore()}>
          {t.BTN_CHECKPOINT_RESTORE}
        </Button>
      </div>
    </Show>
  );
};
