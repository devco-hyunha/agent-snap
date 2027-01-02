// 변경사항 탭 패널(diff 아코디언·스테이징·Hunk 되돌리기·로컬 커밋·코멘트)
import { For, Show } from "@solidjs/web";
import { createSignal } from "solid-js";
import { createDiffStore } from "../../state/diff/diff.ts";
import { fetchComments, fetchDiff, postComment } from "../../services/diff.ts";
import {
  commitDiffChanges,
  revertDiffHunk,
  stageDiffFile,
  unstageDiffFile,
} from "../../services/diff-git.ts";
import type { DiffCommentItem } from "../../services/types.ts";
import { postJson } from "../../services/http.ts";
import { useToast } from "../../state/toast/toast.ts";
import { getLocale } from "../../constants/locale";
import { Button } from "../common/button";
import { DiffFileCard } from "./diff-file-card.tsx";
import type { ChangesPanelProps, DiffFileCardProps } from "./changes-panel.types.ts";

export const ChangesPanel = (props: ChangesPanelProps) => {
  const t = getLocale();
  const toast = useToast();
  const [comments, setComments] = createSignal<DiffCommentItem[]>([]);
  const [commitMessage, setCommitMessage] = createSignal("");
  const store = createDiffStore({
    list: fetchDiff,
    addComment: async (file, line, text) => {
      await postComment(props.getSessionId(), file, line, text);
      setComments(await fetchComments(props.getSessionId()));
    },
  });

  const refreshAll = async () => {
    await store.refresh();
    setComments(await fetchComments(props.getSessionId()));
  };
  queueMicrotask(() => void refreshAll());

  const runAction = async (fn: () => Promise<void>, okMsg?: string) => {
    try {
      await fn();
      if (okMsg) toast.showInfo(okMsg);
      await refreshAll();
    } catch {
      toast.showError(t.DIFF_ACTION_FAILED);
    }
  };

  const handleCommit = async () => {
    const msg = commitMessage().trim();
    if (msg.length === 0) return;
    await runAction(async () => {
      await commitDiffChanges(msg);
      setCommitMessage("");
    }, t.DIFF_COMMIT_DONE);
  };

  const cardProps = (file: DiffFileCardProps["file"]): DiffFileCardProps => ({
    file,
    collapsed: !!store.state.collapsed[file.path],
    overflowShown: !!store.state.overflowShown[file.path],
    onToggle: () => store.toggleFile(file.path),
    onShowMore: () => store.showMore(file.path),
    onComment: (line, text) => store.addComment(file.path, line, text),
    onRevert: () => runAction(async () => { await postJson("/diff/revert", { path: file.path }); }, t.DIFF_REVERTED),
    onStage: () => runAction(() => stageDiffFile(file.path)),
    onUnstage: () => runAction(() => unstageDiffFile(file.path)),
    onRevertHunk: (patch) => runAction(() => revertDiffHunk(file.path, patch), t.DIFF_REVERTED),
    onSendToChat: props.onSendToChat,
  });

  return (
    <div class="flex h-full min-h-0 flex-col gap-2" aria-label={t.ARIA_DIFF_LIST}>
      <div class="flex shrink-0 items-center gap-1">
        <input
          type="text"
          value={commitMessage()}
          placeholder={t.DIFF_COMMIT_PLACEHOLDER}
          class="min-w-0 flex-1 rounded-[var(--radius-control)] border border-line bg-surface px-2 py-1 text-xs text-ink outline-none focus:border-accent"
          onInput={(e) => setCommitMessage(e.currentTarget.value)}
          onKeyDown={(e) => { if (e.key === "Enter") void handleCommit(); }}
        />
        <Button variant="primary" disabled={commitMessage().trim().length === 0} onClick={() => void handleCommit()}>
          {t.DIFF_COMMIT_BTN}
        </Button>
        <Button variant="quiet" onClick={() => void refreshAll()}>{t.BTN_REFRESH}</Button>
      </div>
      <Show when={comments().length > 0}>
        <div class="shrink-0 rounded border border-line bg-surface-raised p-1.5 text-[11px]">
          <p class="mb-1 font-medium text-ink-soft">{t.DIFF_COMMENTS_TITLE} ({comments().length})</p>
          <For each={comments()}>
            {(c) => <p class="truncate font-mono text-ink-muted">{c.file}:{c.line} — {c.text}</p>}
          </For>
        </div>
      </Show>
      <Show when={store.state.loading} fallback={
        <Show when={store.state.files.length > 0} fallback={<p class="p-2 text-xs text-ink-muted">{t.DIFF_EMPTY}</p>}>
          <div class="min-h-0 flex-1 overflow-auto">
            <For each={store.state.files}>{(file) => <DiffFileCard {...cardProps(file)} />}</For>
          </div>
        </Show>
      }>
        <p class="p-2 text-xs text-ink-muted">{t.FILES_LOADING}</p>
      </Show>
    </div>
  );
};
