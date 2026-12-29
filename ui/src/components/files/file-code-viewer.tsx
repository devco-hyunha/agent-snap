// 파일 본문 뷰어(문법 강조·줄 번호·파일 내 검색)
import { For, Show, createMemo, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { highlightFileLines } from "../../state/files/highlight-file.ts";
import type { FileCodeViewerProps } from "./file-code-viewer.types.ts";

export const FileCodeViewer = (props: FileCodeViewerProps) => {
  const t = getLocale();
  const [findQuery, setFindQuery] = createSignal("");

  const rawLines = createMemo(() => (props.content === null ? [] : props.content.split("\n")));
  const codeLines = createMemo(() =>
    props.content === null ? [] : highlightFileLines(props.content, props.selectedPath),
  );

  const matchedLineSet = createMemo(() => {
    const q = findQuery().trim().toLowerCase();
    const set = new Set<number>();
    if (q.length === 0) return set;
    rawLines().forEach((line, idx) => {
      if (line.toLowerCase().includes(q)) set.add(idx);
    });
    return set;
  });

  return (
    <div class="flex min-h-0 flex-1 flex-col overflow-hidden border border-line bg-surface-code">
      <Show when={props.content !== null}>
        <div class="flex shrink-0 items-center gap-2 border-b border-line bg-surface px-2 py-1">
          <input
            type="text"
            value={findQuery()}
            placeholder={t.FILE_FIND_PLACEHOLDER}
            class="min-w-0 flex-1 rounded border border-line bg-surface-raised px-1.5 py-0.5 text-[11px] text-ink outline-none focus:border-accent"
            onInput={(e) => setFindQuery(e.currentTarget.value)}
          />
          <Show when={findQuery().trim().length > 0}>
            <span class="shrink-0 text-[11px] text-ink-muted">
              {matchedLineSet().size > 0 ? `${matchedLineSet().size}` : t.FILE_FIND_NONE}
            </span>
          </Show>
        </div>
        <div class="min-h-0 flex-1 overflow-auto p-2 font-mono text-[11px] leading-relaxed text-ink">
          <For each={codeLines()}>
            {(lineHtml, idx) => (
              <div class={`flex gap-2 ${matchedLineSet().has(idx()) ? "bg-warning/20" : ""}`}>
                <span class="w-8 shrink-0 select-none text-right text-ink-muted">{idx() + 1}</span>
                {/* eslint-disable-next-line solid/no-innerhtml -- highlight.js 이스케이프 출력만 삽입. */}
                <span class="min-w-0 whitespace-pre-wrap break-all" innerHTML={lineHtml || " "} />
              </div>
            )}
          </For>
        </div>
        <Show when={props.truncated}>
          <p class="px-2 pb-2 text-xs text-ink-muted">{t.FILES_TRUNCATED}</p>
        </Show>
      </Show>
    </div>
  );
};
