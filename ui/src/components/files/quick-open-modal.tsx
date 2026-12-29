// Ctrl+P 빠른 파일 열기 모달(재귀 파일 퍼지 필터)
import { For, Show, createEffect, createMemo, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { fetchRecursiveFiles } from "../../services/files.ts";
import { ModalShell } from "../common/modal-shell";
import type { QuickOpenModalProps } from "./quick-open-modal.types.ts";

export const QuickOpenModal = (props: QuickOpenModalProps) => {
  const t = getLocale();
  const [query, setQuery] = createSignal("");
  const [files, setFiles] = createSignal<string[]>([]);
  const [activeIdx, setActiveIdx] = createSignal(0);
  let inputRef: HTMLInputElement | undefined;

  createEffect(
    () => props.open,
    (open) => {
      if (!open) return;
      setQuery("");
      setActiveIdx(0);
      void fetchRecursiveFiles().then(setFiles).catch(() => setFiles([]));
      queueMicrotask(() => inputRef?.focus());
    },
  );

  const filtered = createMemo(() => {
    const q = query().trim().toLowerCase();
    const list = files();
    const matched = q.length === 0 ? list : list.filter((p) => p.toLowerCase().includes(q));
    return matched.slice(0, 20);
  });

  const handleKeyDown = (e: KeyboardEvent) => {
    const items = filtered();
    if (e.key === "ArrowDown" && items.length > 0) {
      e.preventDefault();
      setActiveIdx((i) => (i + 1) % items.length);
    } else if (e.key === "ArrowUp" && items.length > 0) {
      e.preventDefault();
      setActiveIdx((i) => (i - 1 + items.length) % items.length);
    } else if (e.key === "Enter" && items.length > 0) {
      e.preventDefault();
      const picked = items[activeIdx()] ?? items[0];
      if (picked) { props.onSelect(picked); props.onClose(); }
    }
  };

  return (
    <ModalShell open={props.open} ariaLabel={t.QUICK_OPEN_TITLE} onClose={props.onClose} panelClass="w-[460px] max-w-[90vw] p-3">
      <h3 class="mb-2 text-xs font-semibold text-ink-soft">{t.QUICK_OPEN_TITLE}</h3>
      <input
        ref={inputRef}
        type="text"
        value={query()}
        placeholder={t.QUICK_OPEN_PLACEHOLDER}
        class="mb-2 w-full rounded-[var(--radius-control)] border border-line bg-surface px-2.5 py-1.5 font-mono text-xs text-ink outline-none focus:border-accent"
        onInput={(e) => { setQuery(e.currentTarget.value); setActiveIdx(0); }}
        onKeyDown={handleKeyDown}
      />
      <Show when={filtered().length > 0} fallback={<p class="p-2 text-xs text-ink-muted">{t.QUICK_OPEN_EMPTY}</p>}>
        <ul class="max-h-64 overflow-y-auto">
          <For each={filtered()}>
            {(path, idx) => (
              <li>
                <button
                  type="button"
                  class={`w-full truncate rounded px-2 py-1 text-left font-mono text-xs ${
                    idx() === activeIdx() ? "bg-surface-raised text-accent" : "text-ink hover:bg-surface-raised"
                  }`}
                  onClick={() => { props.onSelect(path); props.onClose(); }}
                >
                  {path}
                </button>
              </li>
            )}
          </For>
        </ul>
      </Show>
    </ModalShell>
  );
};
