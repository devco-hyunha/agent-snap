// 파일 탭 패널(필터·새로고침·지연 로드 트리·Ctrl+P 연동·코드 뷰어)
import { For, Show } from "@solidjs/web";
import { createEffect, createMemo, createSignal } from "solid-js";
import { createFilesStore, flattenNodes } from "../../state/files/files.ts";
import { useRequestedFile } from "../../state/files/quick-open.ts";
import { fetchFiles } from "../../services/files.ts";
import { getLocale } from "../../constants/locale";
import { Button } from "../common/button";
import { FileCodeViewer } from "./file-code-viewer";

export const FilesPanel = () => {
  const t = getLocale();
  const store = createFilesStore({ list: fetchFiles });
  const [filter, setFilter] = createSignal("");
  const requested = useRequestedFile();
  queueMicrotask(() => void store.refresh());

  createEffect(
    () => requested(),
    (req) => {
      if (req?.path) void store.openFile(req.path);
    },
  );

  const rows = createMemo(() => {
    const all = flattenNodes(store.state.nodes);
    const q = filter().trim().toLowerCase();
    return q.length === 0 ? all : all.filter((r) => r.node.path.toLowerCase().includes(q));
  });

  const handleSelect = (path: string, isDir: boolean): void => {
    if (isDir) { void store.toggleDir(path); return; }
    void store.openFile(path);
  };

  return (
    <div class="flex h-full min-h-0 flex-col gap-2">
      <div class="flex shrink-0 items-center gap-1">
        <input
          type="text"
          value={filter()}
          placeholder={t.FILES_FILTER_PLACEHOLDER}
          class="min-w-0 flex-1 rounded-[var(--radius-control)] border border-line bg-surface px-2 py-1 text-xs text-ink outline-none focus:border-accent"
          onInput={(e) => setFilter(e.currentTarget.value)}
        />
        <Button variant="quiet" onClick={() => void store.refresh()}>{t.BTN_REFRESH}</Button>
      </div>
      <div class="min-h-0 flex-1 overflow-auto border border-line" role="tree" aria-label={t.ARIA_FILE_TREE}>
        <Show when={store.state.loading} fallback={
          <Show when={rows().length > 0} fallback={<p class="p-2 text-xs text-ink-muted">{t.FILES_EMPTY}</p>}>
            <For each={rows()}>
              {(row) => (
                <button
                  type="button"
                  class="block w-full truncate px-2 py-0.5 text-left text-xs text-ink hover:bg-line aria-selected:bg-line"
                  style={{ "padding-left": `${8 + row.depth * 12}px` }}
                  aria-selected={store.state.selectedPath === row.node.path ? "true" : "false"}
                  onClick={() => handleSelect(row.node.path, row.node.isDir)}
                >
                  {row.node.name}
                </button>
              )}
            </For>
          </Show>
        }>
          <p class="p-2 text-xs text-ink-muted">{t.FILES_LOADING}</p>
        </Show>
      </div>
      <FileCodeViewer
        content={store.state.content}
        selectedPath={store.state.selectedPath}
        truncated={store.state.truncated}
      />
    </div>
  );
};
