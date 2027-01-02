// 파일 탭 패널(필터·CRUD·전역 grep 검색·새로고침·지연 로드 트리·Ctrl+P 연동·CM6 편집기)
import { For, Show } from "@solidjs/web";
import { createEffect, createMemo, createSignal } from "solid-js";
import { createFilesStore, flattenNodes } from "../../state/files/files.ts";
import { useRequestedFile } from "../../state/files/quick-open.ts";
import { fetchFiles } from "../../services/files.ts";
import {
  createFileEntry,
  deleteFileEntry,
  renameFileEntry,
  searchProjectFiles,
} from "../../services/file-ops.ts";
import type { FileSearchMatchItem } from "../../services/types.ts";
import { useToast } from "../../state/toast/toast.ts";
import { getLocale } from "../../constants/locale";
import { Button } from "../common/button";
import { FileCodeViewer } from "./file-code-viewer";
import type { FilesPanelProps } from "./files-panel.types.ts";

export const FilesPanel = (props: FilesPanelProps) => {
  const t = getLocale();
  const toast = useToast();
  const store = createFilesStore({ list: fetchFiles });
  const [filter, setFilter] = createSignal("");
  const [grepQuery, setGrepQuery] = createSignal("");
  const [grepMatches, setGrepMatches] = createSignal<readonly FileSearchMatchItem[]>([]);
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

  const handleCreate = async () => {
    const path = window.prompt(t.FILE_NEW_BTN);
    if (!path || path.trim().length === 0) return;
    const isDir = path.trim().endsWith("/");
    try {
      await createFileEntry(path.trim().replace(/\/+$/, ""), isDir);
      await store.refresh();
    } catch {
      toast.showError(t.FILE_SAVE_FAILED);
    }
  };

  const handleRename = async () => {
    const from = store.state.selectedPath;
    if (!from) return;
    const to = window.prompt(t.FILE_RENAME_BTN, from);
    if (!to || to.trim() === "" || to.trim() === from) return;
    try {
      await renameFileEntry(from, to.trim());
      await store.refresh();
    } catch {
      toast.showError(t.FILE_SAVE_FAILED);
    }
  };

  const handleDelete = async () => {
    const target = store.state.selectedPath;
    if (!target || !window.confirm(`${t.FILE_DELETE_CONFIRM}\n${target}`)) return;
    try {
      await deleteFileEntry(target);
      await store.refresh();
    } catch {
      toast.showError(t.FILE_SAVE_FAILED);
    }
  };

  const handleGrep = async () => {
    const q = grepQuery().trim();
    if (q.length === 0) { setGrepMatches([]); return; }
    try {
      const res = await searchProjectFiles(q);
      setGrepMatches(res.matches);
    } catch {
      setGrepMatches([]);
    }
  };

  return (
    <div class="flex h-full min-h-0 flex-col gap-1.5">
      <div class="flex shrink-0 items-center gap-1">
        <input
          type="text"
          value={filter()}
          placeholder={t.FILES_FILTER_PLACEHOLDER}
          class="min-w-0 flex-1 rounded-[var(--radius-control)] border border-line bg-surface px-2 py-1 text-xs text-ink outline-none focus:border-accent"
          onInput={(e) => setFilter(e.currentTarget.value)}
        />
        <Button variant="quiet" onClick={() => void handleCreate()}>{t.FILE_NEW_BTN}</Button>
        <Show when={store.state.selectedPath}>
          <Button variant="quiet" onClick={() => void handleRename()}>{t.FILE_RENAME_BTN}</Button>
          <Button variant="quiet" onClick={() => void handleDelete()}>{t.BTN_DELETE}</Button>
        </Show>
        <Button variant="quiet" onClick={() => void store.refresh()}>{t.BTN_REFRESH}</Button>
      </div>
      <div class="flex shrink-0 items-center gap-1">
        <input
          type="text"
          value={grepQuery()}
          placeholder={t.FILE_SEARCH_GLOBAL_PLACEHOLDER}
          class="min-w-0 flex-1 rounded-[var(--radius-control)] border border-line bg-surface px-2 py-1 text-xs text-ink outline-none focus:border-accent"
          onInput={(e) => setGrepQuery(e.currentTarget.value)}
          onKeyDown={(e) => { if (e.key === "Enter") void handleGrep(); }}
        />
      </div>
      <Show when={grepMatches().length > 0}>
        <div class="max-h-28 shrink-0 overflow-auto rounded border border-line bg-surface-raised p-1 text-[11px]">
          <For each={grepMatches()}>
            {(m) => (
              <button
                type="button"
                class="block w-full truncate px-1 py-0.5 text-left font-mono text-ink hover:bg-line"
                onClick={() => void store.openFile(m.path)}
              >
                {m.path}:{m.line} — {m.text}
              </button>
            )}
          </For>
        </div>
      </Show>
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
        onAttachSelection={props.onAttachSelection}
      />
    </div>
  );
};
