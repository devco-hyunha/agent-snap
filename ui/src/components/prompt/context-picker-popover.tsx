// 입력창 `+ 컨텍스트` 피커(작업 폴더 파일 검색 및 이미지 선택)
import { For, Show, createMemo, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { fetchRecursiveFiles } from "../../services/files.ts";
import { imageItemsFromDrop } from "../../state/prompt/attachments.ts";
import { Button } from "../common/button";
import type { PromptStoreOnlyProps } from "./prompt-store-only.types.ts";

export const ContextPickerPopover = (props: PromptStoreOnlyProps) => {
  const t = getLocale();
  const [open, setOpen] = createSignal(false);
  const [query, setQuery] = createSignal("");
  const [files, setFiles] = createSignal<string[]>([]);
  let fileInputRef: HTMLInputElement | undefined;

  const toggle = () => {
    const next = !open();
    setOpen(next);
    if (next) {
      setQuery("");
      void fetchRecursiveFiles().then(setFiles).catch(() => setFiles([]));
    }
  };

  const filtered = createMemo(() => {
    const q = query().trim().toLowerCase();
    const list = files();
    const matched = q.length === 0 ? list : list.filter((p) => p.toLowerCase().includes(q));
    return matched.slice(0, 12);
  });

  const handleImagePick = async (event: Event) => {
    const input = event.currentTarget as HTMLInputElement;
    if (!input.files || input.files.length === 0) return;
    const items = await imageItemsFromDrop(Array.from(input.files));
    props.store.addFiles(items);
    input.value = "";
    setOpen(false);
  };

  return (
    <div class="relative">
      <Button variant="chip" class="text-ink-soft" onClick={toggle}>
        {t.BTN_ADD_CONTEXT}
      </Button>
      <input
        ref={fileInputRef}
        type="file"
        accept="image/png,image/jpeg,image/gif,image/webp"
        multiple
        class="hidden"
        onChange={(e) => void handleImagePick(e)}
      />
      <Show when={open()}>
        <div class="absolute bottom-full left-0 z-40 mb-1 w-64 rounded-[var(--radius-card)] border border-line-strong bg-surface-overlay p-2 shadow-lg">
          <div class="mb-1.5 flex items-center justify-between gap-1">
            <span class="text-[11px] font-medium text-ink-soft">{t.CONTEXT_ADD_FILE}</span>
            <Button variant="quiet" onClick={() => fileInputRef?.click()}>
              {t.CONTEXT_ADD_IMAGE}
            </Button>
          </div>
          <input
            type="text"
            value={query()}
            placeholder={t.CONTEXT_PICK_PLACEHOLDER}
            class="mb-1.5 w-full rounded-[var(--radius-control)] border border-line bg-surface px-2 py-1 text-xs text-ink outline-none"
            onInput={(e) => setQuery(e.currentTarget.value)}
            onKeyDown={(e) => { if (e.key === "Escape") setOpen(false); }}
          />
          <ul class="max-h-40 overflow-y-auto">
            <For each={filtered()}>
              {(path) => (
                <li>
                  <button
                    type="button"
                    class="w-full truncate rounded px-1.5 py-1 text-left font-mono text-[11px] text-ink hover:bg-surface-raised"
                    onClick={() => { props.store.addContextFile(path); setOpen(false); }}
                  >
                    @{path}
                  </button>
                </li>
              )}
            </For>
          </ul>
        </div>
      </Show>
    </div>
  );
};
