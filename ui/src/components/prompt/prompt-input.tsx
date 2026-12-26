// 입력창 뷰. textarea·전송 버튼·첨부 칩을 그리고 드롭·붙여넣기를 store로 넘긴다.
import { For, Show } from "solid-js";
import { Button } from "@kobalte/core/button";
import { TextField } from "@kobalte/core/text-field";
import { getLocale } from "../../constants/locale";
import {
  imageItemsFromClipboard,
  imageItemsFromDrop,
} from "../../state/prompt/attachments.ts";
import { QueueActions } from "./queue-actions";
import type { PromptStore } from "../../types/prompt.types";

const BASE_INPUT_CLASS =
  "w-full resize-none rounded border border-line bg-surface p-2 text-sm text-ink outline-none";

export const PromptInput = (props: { store: PromptStore }) => {
  const t = getLocale();
  const { store } = props;

  const handleKeyDown = (event: KeyboardEvent) => {
    if (event.key !== "Enter" || event.shiftKey) return;
    event.preventDefault();
    void store.submit();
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
                  class="ml-1 text-ink-muted"
                  aria-label={t.BTN_ATTACHMENT_REMOVE}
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
            class="rounded border border-line px-3 py-1 text-sm text-ink"
            aria-label={t.BTN_INTERRUPT}
            onClick={() => void store.interrupt()}
          >
            {t.BTN_INTERRUPT}
          </Button>
          <Show when={store.state.queueCount > 0}>
            <span class="text-xs text-ink-muted">
              {t.QUEUE_COUNT.replace("{count}", String(store.state.queueCount))}
            </span>
          </Show>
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
          onChange={(value) => store.setText(value)}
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
          class="rounded border border-line px-3 py-2 text-sm text-ink disabled:opacity-50"
          disabled={store.state.phase === "sending"}
          aria-label={t.BTN_SEND}
          onClick={() => void store.submit()}
        >
          {t.BTN_SEND}
        </Button>
      </div>
    </section>
  );
};