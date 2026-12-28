// 변경사항 탭 패널. 파일별 diff 아코디언을 그리고 인라인 코멘트를 세션으로 보낸다.
import { For, Show } from "@solidjs/web";
import { createDiffStore } from "../../state/diff/diff.ts";
import { fetchDiff, postComment } from "../../services/diff.ts";
import { getLocale } from "../../constants/locale";
import { DiffFileCard } from "./diff-file-card.tsx";
import type { ChangesPanelProps, DiffFileCardProps } from "./changes-panel.types.ts";

/**
 * 변경사항 패널을 그린다. 파일별 아코디언 목록과 빈 상태 안내를 보여준다.
 *
 * @param props - 현재 세션 지목 함수
 * @returns 변경사항 패널
 */
export const ChangesPanel = (props: ChangesPanelProps) => {
  const t = getLocale();
  const store = createDiffStore({
    list: fetchDiff,
    addComment: (file, line, text) => postComment(props.getSessionId(), file, line, text),
  });
  // SolidJS 2: 소유 스코프 안 반응형 쓰기는 금지되므로 마이크로태스크로 미룬다.
  queueMicrotask(() => void store.refresh());

  const cardProps = (file: DiffFileCardProps["file"]): DiffFileCardProps => ({
    file,
    collapsed: !!store.state.collapsed[file.path],
    overflowShown: !!store.state.overflowShown[file.path],
    onToggle: () => store.toggleFile(file.path),
    onShowMore: () => store.showMore(file.path),
    onComment: (line, text) => store.addComment(file.path, line, text),
  });

  return (
    <div class="flex h-full min-h-0 flex-col gap-2" aria-label={t.ARIA_DIFF_LIST}>
      <Show
        when={store.state.loading}
        fallback={
          <Show
            when={store.state.files.length > 0}
            fallback={<p class="p-2 text-xs text-ink-muted">{t.DIFF_EMPTY}</p>}
          >
            <div class="min-h-0 flex-1 overflow-auto">
              <For each={store.state.files}>{(file) => <DiffFileCard {...cardProps(file)} />}</For>
            </div>
          </Show>
        }
      >
        <p class="p-2 text-xs text-ink-muted">{t.FILES_LOADING}</p>
      </Show>
    </div>
  );
};