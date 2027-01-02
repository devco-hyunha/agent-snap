// 입력창 `+ 컨텍스트` 다종 8종 피커(파일·폴더·Diff·심볼·터미널·규칙·URL·세션 + 이미지)
import { For, Show, createMemo, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { CONTEXT_MENTION_KINDS } from "../../constants/prompt.constants.ts";
import { fetchRecursiveFiles } from "../../services/files.ts";
import { imageItemsFromDrop } from "../../state/prompt/attachments.ts";
import type { ContextMentionKind } from "../../state/prompt/autocomplete.types.ts";
import type { ContextItemPayload } from "../../types/prompt.types.ts";
import { Button } from "../common/button";
import type { PromptStoreOnlyProps } from "./prompt-store-only.types.ts";

export const ContextPickerPopover = (props: PromptStoreOnlyProps) => {
  const t = getLocale();
  const [open, setOpen] = createSignal(false);
  const [kind, setKind] = createSignal<ContextMentionKind>("file");
  const [query, setQuery] = createSignal("");
  const [files, setFiles] = createSignal<string[]>([]);
  let fileInputRef: HTMLInputElement | undefined;

  const kindLabel = (k: ContextMentionKind): string => {
    const map: Record<ContextMentionKind, string> = {
      file: t.CONTEXT_KIND_FILE,
      folder: t.CONTEXT_KIND_FOLDER,
      diff: t.CONTEXT_KIND_DIFF,
      symbol: t.CONTEXT_KIND_SYMBOL,
      terminal: t.CONTEXT_KIND_TERMINAL,
      rules: t.CONTEXT_KIND_RULES,
      url: t.CONTEXT_KIND_URL,
      session: t.CONTEXT_KIND_SESSION,
    };
    return map[k];
  };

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

  const addTypedItem = () => {
    const val = query().trim();
    const current = kind();
    let payload: ContextItemPayload | null = null;
    let label = "";
    if (current === "diff") {
      payload = val.length > 0 ? { type: "diff", path: val } : { type: "diff" };
      label = val.length > 0 ? `@diff:${val}` : "@diff";
    } else if (current === "terminal") {
      payload = { type: "terminal", tail_lines: 120 };
      label = "@terminal";
    } else if (current === "rules") {
      payload = val.length > 0 ? { type: "rules", path: val } : { type: "rules" };
      label = val.length > 0 ? `@rules:${val}` : "@rules";
    } else if (current === "folder" && val.length > 0) {
      payload = { type: "folder", path: val };
      label = `@folder:${val}`;
    } else if (current === "symbol" && val.length > 0) {
      payload = { type: "symbol", query: val };
      label = `@symbol:${val}`;
    } else if (current === "url" && val.length > 0) {
      payload = { type: "url", url: val };
      label = `@url:${val}`;
    } else if (current === "session" && val.length > 0) {
      payload = { type: "session", session_id: val };
      label = `@session:${val}`;
    }
    if (!payload) return;
    props.store.addContextItem({ id: `${current}:${val}`, label, payload });
    setOpen(false);
  };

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
        <div class="absolute bottom-full left-0 z-40 mb-1 w-72 rounded-[var(--radius-card)] border border-line-strong bg-surface-overlay p-2 shadow-lg">
          <div class="mb-1.5 flex items-center justify-between gap-1">
            <span class="text-[11px] font-medium text-ink-soft">{t.BTN_ADD_CONTEXT}</span>
            <Button variant="quiet" onClick={() => fileInputRef?.click()}>
              {t.CONTEXT_ADD_IMAGE}
            </Button>
          </div>
          <div class="mb-1.5 flex flex-wrap gap-1">
            <For each={CONTEXT_MENTION_KINDS}>
              {(k) => (
                <button
                  type="button"
                  class={`rounded px-1.5 py-0.5 text-[11px] ${
                    kind() === k ? "bg-accent text-white" : "bg-surface-raised text-ink-soft hover:text-ink"
                  }`}
                  onClick={() => setKind(k)}
                >
                  {kindLabel(k)}
                </button>
              )}
            </For>
          </div>
          <div class="mb-1.5 flex gap-1">
            <input
              type="text"
              value={query()}
              placeholder={kind() === "file" ? t.CONTEXT_PICK_PLACEHOLDER : t.CONTEXT_INPUT_PLACEHOLDER}
              class="flex-1 rounded-[var(--radius-control)] border border-line bg-surface px-2 py-1 text-xs text-ink outline-none"
              onInput={(e) => setQuery(e.currentTarget.value)}
              onKeyDown={(e) => {
                if (e.key === "Escape") setOpen(false);
                if (e.key === "Enter" && kind() !== "file") addTypedItem();
              }}
            />
            <Show when={kind() !== "file"}>
              <Button variant="primary" onClick={addTypedItem}>
                {t.BTN_ADD}
              </Button>
            </Show>
          </div>
          <Show when={kind() === "file"}>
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
          </Show>
        </div>
      </Show>
    </div>
  );
};
