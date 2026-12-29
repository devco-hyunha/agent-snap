// 입력창 뷰. textarea·전송 버튼·첨부 칩을 그리고 드롭·붙여넣기를 store로 넘긴다.
import { For, Show, createEffect, createSignal } from "solid-js";
import { TextField } from "@kobalte/core/text-field";
import { Button } from "../common/button";
import { getLocale } from "../../constants/locale";
import { fetchModels } from "../../services/models.ts";
import { restoreCheckpoint } from "../../services/checkpoint.ts";
import type { CheckpointMode, ModelChoice } from "../../services/types.ts";
import { useToast } from "../../state/toast/toast.ts";
import {
  imageItemsFromClipboard,
  imageItemsFromDrop,
} from "../../state/prompt/attachments.ts";
import { QueueActions } from "./queue-actions";
import { isImeKeyEvent } from "../shortcuts/input/is-ime-event.ts";
import type { PromptStore } from "../../types/prompt.types";

const BASE_INPUT_CLASS =
  "w-full resize-none rounded border border-line bg-surface p-2 text-sm text-ink outline-none";

export const PromptInput = (props: {
  store: PromptStore;
  sessionId?: string;
  onHistoryRefresh?: () => void;
}) => {
  const t = getLocale();
  const toast = useToast();
  const { store } = props;
  const [models, setModels] = createSignal<ModelChoice[]>([]);
  const [checkpointMode, setCheckpointMode] = createSignal<CheckpointMode>("both");

  const handleRestoreCheckpoint = async () => {
    const sid = props.sessionId ?? "";
    if (sid.length === 0) return;
    try {
      const result = await restoreCheckpoint(sid, checkpointMode());
      if (result.restored_prompt && result.restored_prompt.length > 0) {
        store.setText(result.restored_prompt);
      }
      if (result.conversation_restored) {
        props.onHistoryRefresh?.();
      }
      toast.showInfo(t.CHECKPOINT_RESTORED);
    } catch {
      toast.showError(t.CHECKPOINT_FAILED);
    }
  };

  createEffect(
    () => {},
    () => {
      void fetchModels().then(setModels);
    },
  );

  const handleKeyDown = (event: KeyboardEvent) => {
    if (isImeKeyEvent(event) || event.key !== "Enter" || event.shiftKey) return;
    event.preventDefault();
    const target = event.currentTarget as HTMLTextAreaElement | null;
    void store.submit();
    // Enter 직후 브라우저/Kobalte가 남기는 잔여 개행을 즉시 비운다.
    if (target) target.value = "";
  };

  const handlePaste = async (event: ClipboardEvent) => {
    const items = event.clipboardData?.items;
    if (items === undefined) return;
    const collected = await imageItemsFromClipboard(Array.from(items));
    if (collected.length === 0) return;
    event.preventDefault();
    store.addFiles(collected);
  };

  const handleDrop = async (event: DragEvent) => {
    const files = event.dataTransfer?.files;
    if (files === undefined) return;
    event.preventDefault();
    store.addFiles(await imageItemsFromDrop(Array.from(files)));
  };

  return (
    <section
      class="flex flex-col gap-1 border-t border-line p-2"
      onDrop={handleDrop}
      onDragOver={(event) => event.preventDefault()}
    >
      <Show when={store.state.attachments.length > 0}>
        <div class="flex flex-wrap gap-1">
          <For each={store.state.attachments}>
            {(attachment, index) => (
              <span class="rounded bg-line px-2 py-0.5 text-xs text-ink-soft">
                {attachment.name}
                <Button
                  variant="quiet"
                  class="ml-1"
                  ariaLabel={t.BTN_ATTACHMENT_REMOVE}
                  onClick={() => store.removeAttachment(index())}
                >
                  ×
                </Button>
              </span>
            )}
          </For>
        </div>
      </Show>
      <Show when={store.state.rejections.length > 0}>
        <p class="text-xs text-ink-muted" role="alert">
          {store.state.rejections.map((key) => t[key]).join(", ")}
        </p>
      </Show>
      <Show when={store.state.isRunning}>
        <div class="flex items-center gap-2">
          <Button
            variant="primary"
            ariaLabel={t.BTN_INTERRUPT}
            onClick={() => void store.interrupt()}
          >
            {t.BTN_INTERRUPT}
          </Button>
        </div>
      </Show>
      <QueueActions
        queueCount={store.state.queueCount}
        onEdit={() => {
          const draft = window.prompt(t.QUEUE_EDIT_PROMPT, store.state.text);
          if (draft !== null) void store.updateQueuedMessage(draft);
        }}
        onCancel={() => void store.cancelQueuedMessage()}
      />
      <div class="flex items-end gap-2">
        <TextField
          class="flex-1"
          value={store.state.text}
          onChange={(value) => {
            if (store.state.phase === "sending" && value.trim().length === 0) return;
            store.setText(value);
          }}
        >
          <TextField.TextArea
            class={BASE_INPUT_CLASS}
            rows={2}
            placeholder={t.PLACEHOLDER_PROMPT}
            aria-label={t.ARIA_PROMPT}
            onKeyDown={handleKeyDown}
            onPaste={handlePaste}
          />
        </TextField>
        <Button
          variant="primary"
          disabled={store.state.phase === "sending"}
          ariaLabel={t.BTN_SEND}
          onClick={() => void store.submit()}
        >
          {t.BTN_SEND}
        </Button>
      </div>
      <div class="flex flex-wrap items-center justify-between gap-2 pt-1 text-xs">
        <div class="flex items-center gap-2">
          <select
            aria-label={t.ARIA_MODEL_SELECT}
            value={store.state.selectedModel ?? ""}
            onChange={(e) => store.setModel((e.target as HTMLSelectElement).value)}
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
            selected={store.state.planMode}
            class="px-2 py-0.5 text-xs font-medium"
            onClick={() => store.togglePlanMode()}
          >
            {store.state.planMode ? t.MODE_PLAN : t.MODE_BUILD}
          </Button>
        </div>
        <Show when={props.sessionId && props.sessionId.length > 0 && !store.state.isRunning}>
          <div class="flex items-center gap-1">
            <select
              value={checkpointMode()}
              onChange={(e) => setCheckpointMode((e.target as HTMLSelectElement).value as CheckpointMode)}
              class="rounded-[var(--radius-control)] border border-line bg-surface-raised px-1.5 py-0.5 text-[11px] text-ink-soft outline-none"
            >
              <option value="both">{t.CHECKPOINT_MODE_BOTH}</option>
              <option value="code">{t.CHECKPOINT_MODE_CODE}</option>
              <option value="conversation">{t.CHECKPOINT_MODE_CONVERSATION}</option>
            </select>
            <Button
              variant="chip"
              class="text-ink-soft"
              onClick={() => void handleRestoreCheckpoint()}
            >
              {t.BTN_CHECKPOINT_RESTORE}
            </Button>
          </div>
        </Show>
      </div>
    </section>
  );
};