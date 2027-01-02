// 큐 대기 항목 개별 카드 목록 UI(인라인 수정·취소·즉시 전달)
import { For, Show, createEffect, createSignal } from "solid-js";
import { Button } from "../common/button";
import { getLocale } from "../../constants/locale";
import type { QueueActionsProps } from "../../types/queue-actions.types";

export const QueueActions = (props: QueueActionsProps) => {
  const t = getLocale();
  const [editingIndex, setEditingIndex] = createSignal<number | null>(null);
  const [draft, setDraft] = createSignal("");

  createEffect(
    () => props.queueCount,
    (count) => {
      const current = editingIndex();
      if (count === 0 || (current !== null && current >= count)) {
        setEditingIndex(null);
        setDraft("");
      }
    },
  );

  const items = () =>
    props.queuedMessages.length > 0
      ? props.queuedMessages
      : Array.from({ length: props.queueCount }, (_, i) => `#${i + 1}`);

  const startEdit = (index: number, current: string) => {
    setDraft(current);
    setEditingIndex(index);
  };

  const commit = (index: number) => {
    const trimmed = draft().trim();
    setEditingIndex(null);
    if (trimmed.length > 0) props.onEditAt(index, trimmed);
  };

  return (
    <Show when={props.queueCount > 0}>
      <div class="flex flex-col gap-1 rounded-[var(--radius-control)] border border-line bg-surface-raised p-2">
        <div class="flex items-center justify-between gap-2">
          <span class="text-xs font-medium text-ink-muted">
            {t.QUEUE_COUNT.replace("{count}", String(props.queueCount))}
          </span>
          <Show when={props.onFlush}>
            <Button variant="primary" onClick={() => props.onFlush?.()}>
              {t.BTN_QUEUE_FLUSH}
            </Button>
          </Show>
        </div>
        <For each={items()}>
          {(msg, idx) => (
            <div class="flex items-center gap-1.5 rounded border border-line bg-surface px-2 py-1 text-xs">
              <Show
                when={editingIndex() === idx()}
                fallback={
                  <>
                    <span class="min-w-0 flex-1 truncate text-ink">{msg}</span>
                    <Button variant="soft" onClick={() => startEdit(idx(), msg)}>
                      {t.BTN_QUEUE_EDIT}
                    </Button>
                    <Button variant="soft" onClick={() => props.onCancelAt(idx())}>
                      {t.BTN_QUEUE_CANCEL}
                    </Button>
                  </>
                }
              >
                <input
                  type="text"
                  value={draft()}
                  placeholder={t.QUEUE_EDIT_PROMPT}
                  class="min-w-0 flex-1 rounded-[var(--radius-control)] border border-accent bg-surface px-1.5 py-0.5 text-xs text-ink outline-none"
                  onInput={(e) => setDraft(e.currentTarget.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") { e.preventDefault(); commit(idx()); }
                    else if (e.key === "Escape") { e.preventDefault(); setEditingIndex(null); }
                  }}
                />
                <Button variant="primary" onClick={() => commit(idx())}>{t.BTN_SEND}</Button>
                <Button variant="quiet" onClick={() => setEditingIndex(null)}>{t.BTN_CLOSE}</Button>
              </Show>
            </div>
          )}
        </For>
      </div>
    </Show>
  );
};
