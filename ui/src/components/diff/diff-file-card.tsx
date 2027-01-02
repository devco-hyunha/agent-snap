// 파일 카드 컴포넌트. 파일별 아코디언 본문·스테이징·Hunk 되돌리기·라인 인라인 코멘트.
import { For, Show } from "@solidjs/web";
import { createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { Button } from "../common/button";
import { DIFF_MAX_LINES_PER_FILE } from "../../constants/diff.constants.ts";
import { countFileLines, overflowLines } from "../../state/diff/diff.ts";
import { DiffCommentBox } from "./diff-comment-box.tsx";
import { DiffFileHeader } from "./diff-file-header.tsx";
import type { DiffFileCardProps } from "./changes-panel.types.ts";
import type { DiffHunkView, DiffLineView } from "../../types/diff.types.ts";

const rowClasses: Record<DiffLineView["kind"], string> = {
  context: "text-ink-muted",
  deleted: "bg-danger/10 text-danger",
  added: "bg-success/10 text-success",
};

const buildHunkPatch = (filePath: string, hunk: DiffHunkView): string => {
  const body = hunk.lines
    .map((line) => {
      const prefix = line.kind === "added" ? "+" : line.kind === "deleted" ? "-" : " ";
      return `${prefix}${line.text}`;
    })
    .join("\n");
  return `--- a/${filePath}\n+++ b/${filePath}\n${hunk.header}\n${body}\n`;
};

export const DiffFileCard = (props: DiffFileCardProps) => {
  const t = getLocale();
  const total = () => countFileLines(props.file.hunks);
  const hidden = () => overflowLines(total());
  const limit = () => (props.overflowShown ? total() : DIFF_MAX_LINES_PER_FILE);
  const [commentLine, setCommentLine] = createSignal<number | null>(null);

  return (
    <div class="border border-line">
      <DiffFileHeader
        path={props.file.path}
        totalLines={total()}
        collapsed={props.collapsed}
        onToggle={props.onToggle}
        onRevert={props.onRevert}
        onStage={props.onStage}
        onUnstage={props.onUnstage}
      />
      <Show when={!props.collapsed}>
        <div class="max-h-96 overflow-auto">
          <For each={props.file.hunks}>
            {(hunk) => (
              <div>
                <div class="flex items-center justify-between bg-line px-2 py-0.5 text-[10px] text-ink-muted">
                  <span>{hunk.header}</span>
                  <Show when={props.onRevertHunk}>
                    <button
                      type="button"
                      class="text-danger hover:underline"
                      onClick={() => void props.onRevertHunk?.(buildHunkPatch(props.file.path, hunk))}
                    >
                      {t.DIFF_REVERT_HUNK_BTN}
                    </button>
                  </Show>
                </div>
                <For each={hunk.lines.slice(0, limit())}>
                  {(line) => (
                    <div class={`grid grid-cols-2 gap-1 px-2 font-mono text-[11px] ${rowClasses[line.kind]}`}>
                      <span class="truncate">
                        {line.old_number ?? ""} {line.text}
                      </span>
                      <Show when={line.new_number !== null}>
                        <span class="truncate">
                          {line.new_number} {line.text}
                          <button
                            type="button"
                            class="ml-1 text-ink-muted hover:text-ink"
                            onClick={() => setCommentLine(line.new_number)}
                          >
                            {t.BTN_DIFF_COMMENT}
                          </button>
                        </span>
                      </Show>
                    </div>
                  )}
                </For>
              </div>
            )}
          </For>
          <Show when={hidden() > 0 && !props.overflowShown}>
            <div class="px-2 py-1">
              <p class="text-[10px] text-ink-muted">{t.DIFF_COLLAPSED.replace("{count}", String(hidden()))}</p>
              <Button variant="ghost" class="text-[10px] no-underline" onClick={props.onShowMore}>
                {t.BTN_DIFF_SHOW_MORE}
              </Button>
            </div>
          </Show>
          <Show when={commentLine() !== null}>
            <DiffCommentBox
              onSubmit={(text) => {
                const line = commentLine();
                return line === null ? Promise.resolve() : props.onComment(line, text);
              }}
              onSendToChat={
                props.onSendToChat
                  ? (text) => {
                      const line = commentLine();
                      if (line !== null && text.trim().length > 0) {
                        props.onSendToChat?.(`@${props.file.path}:${line} ${text.trim()}`);
                      }
                    }
                  : undefined
              }
              onClose={() => setCommentLine(null)}
            />
          </Show>
        </div>
      </Show>
    </div>
  );
};
