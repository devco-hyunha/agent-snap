// 체크포인트 타임라인 선택·Diff 미리보기·복원 컨트롤.
import { For, Show, createEffect, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { fetchCheckpointDiff, fetchCheckpoints, restoreCheckpoint } from "../../services/checkpoint.ts";
import type { CheckpointMode, CheckpointSummaryItem } from "../../services/types.ts";
import { useToast } from "../../state/toast/toast.ts";
import { Button } from "../common/button";
import { ModalShell } from "../common/modal-shell";
import type { CheckpointSelectorProps } from "./checkpoint-selector.types.ts";

export const CheckpointSelector = (props: CheckpointSelectorProps) => {
  const t = getLocale();
  const toast = useToast();
  const [items, setItems] = createSignal<CheckpointSummaryItem[]>([]);
  const [selectedTurn, setSelectedTurn] = createSignal<string>("");
  const [mode, setMode] = createSignal<CheckpointMode>("both");
  const [diffOpen, setDiffOpen] = createSignal(false);
  const [diffText, setDiffText] = createSignal("");

  createEffect(
    () => props.sessionId ?? "",
    (sid) => {
      if (sid.length === 0) { setItems([]); return; }
      void fetchCheckpoints(sid).then(setItems);
    },
  );

  const resolvedTurnIndex = (): number | undefined => {
    const raw = Number(selectedTurn());
    if (Number.isInteger(raw) && raw > 0) return raw;
    const list = items();
    return list.length > 0 ? list[list.length - 1]?.index : undefined;
  };

  const handlePreviewDiff = async () => {
    const sid = props.sessionId ?? "";
    const idx = resolvedTurnIndex();
    if (sid.length === 0 || !idx) return;
    try {
      const diff = await fetchCheckpointDiff(sid, idx);
      setDiffText(diff);
      setDiffOpen(true);
    } catch {
      toast.showError(t.CHECKPOINT_FAILED);
    }
  };

  const handleRestore = async () => {
    const sid = props.sessionId ?? "";
    if (sid.length === 0) return;
    const turnIdx = Number(selectedTurn());
    try {
      const result = await restoreCheckpoint(
        sid,
        mode(),
        Number.isInteger(turnIdx) && turnIdx > 0 ? turnIdx : undefined,
      );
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
          <Button variant="chip" class="text-ink-soft" onClick={() => void handlePreviewDiff()}>
            {t.CHECKPOINT_DIFF_PREVIEW}
          </Button>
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
      <ModalShell
        open={diffOpen()}
        ariaLabel={t.CHECKPOINT_DIFF_PREVIEW}
        onClose={() => setDiffOpen(false)}
        panelClass="max-h-[80vh] w-[640px] overflow-auto p-4"
      >
        <div class="mb-2 flex items-center justify-between">
          <h2 class="text-sm font-semibold text-ink">{t.CHECKPOINT_DIFF_PREVIEW}</h2>
          <Button variant="quiet" onClick={() => setDiffOpen(false)}>
            {t.BTN_CLOSE}
          </Button>
        </div>
        <Show
          when={diffText().trim().length > 0}
          fallback={<p class="text-xs text-ink-muted">{t.CHECKPOINT_DIFF_EMPTY}</p>}
        >
          <pre class="overflow-x-auto rounded border border-line bg-surface-code p-2 font-mono text-[11px] text-ink">
            {diffText()}
          </pre>
        </Show>
      </ModalShell>
    </Show>
  );
};
