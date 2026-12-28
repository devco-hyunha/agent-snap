// 파일 탭 패널. 프로젝트 파일 트리를 지연 로드하고 선택 파일을 읽기 전용으로 보여준다.
import { For, Show } from "@solidjs/web";
import { createFilesStore, flattenNodes } from "../../state/files/files.ts";
import { fetchFiles } from "../../services/files.ts";
import { getLocale } from "../../constants/locale";

/**
 * 파일 패널을 그린다. 위쪽은 트리, 아래쪽은 선택 파일 내용 뷰어다.
 *
 * @returns 파일 패널
 */
export const FilesPanel = () => {
  const t = getLocale();
  const store = createFilesStore({ list: fetchFiles });
  // SolidJS 2: 소유 스코프 안 반응형 쓰기는 금지되므로 마이크로태스크로 미룬다.
  queueMicrotask(() => void store.refresh());
  const rows = () => flattenNodes(store.state.nodes);

  const handleSelect = (path: string, isDir: boolean): void => {
    if (isDir) {
      void store.toggleDir(path);
      return;
    }
    void store.openFile(path);
  };

  return (
    <div class="flex h-full min-h-0 flex-col gap-2">
      <div
        class="min-h-0 flex-1 overflow-auto border border-line"
        role="tree"
        aria-label={t.ARIA_FILE_TREE}
      >
        <Show
          when={store.state.loading}
          fallback={
            <Show
              when={rows().length > 0}
              fallback={<p class="p-2 text-xs text-ink-muted">{t.FILES_EMPTY}</p>}
            >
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
          }
        >
          <p class="p-2 text-xs text-ink-muted">{t.FILES_LOADING}</p>
        </Show>
      </div>
      <div class="min-h-0 flex-1 overflow-auto border border-line">
        <Show when={store.state.content !== null}>
          <pre class="whitespace-pre-wrap break-all p-2 text-xs text-ink">
            {store.state.content}
          </pre>
          <Show when={store.state.truncated}>
            <p class="px-2 pb-2 text-xs text-ink-muted">{t.FILES_TRUNCATED}</p>
          </Show>
        </Show>
      </div>
    </div>
  );
};