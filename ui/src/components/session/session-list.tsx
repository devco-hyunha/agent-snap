// 좌측 세션 목록(실시간 검색·상태 필터·우클릭 메뉴·인라인 이름 편집·고정·보관함 복원)
import { For, Show, createEffect, createMemo, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { Button } from "../common/button";
import { fetchWorkspace } from "../../services/workspace.ts";
import type { WorkspaceInfo } from "../../services/types.ts";
import { useSessions } from "../../state/session/session-store";
import { sortSessionsWithPins } from "../../state/session/session-pins.ts";
import { filterSessions } from "../../state/session/session-filter.ts";
import type { SessionFilterMode } from "../../state/session/session-filter.types.ts";
import type { SessionListProps } from "../../types/session-list.types";
import { ArchivedSessionsModal } from "./archived-sessions-modal";
import { SessionRow } from "./session-row";
import { useSessionListActions } from "./use-session-list-actions";

const FILTER_MODES: readonly SessionFilterMode[] = ["all", "pinned", "running", "waiting"];

export const SessionList = (props: SessionListProps) => {
  const t = getLocale();
  const { sessions, labelOf, statusOf, loading, refresh } = useSessions();
  const [workspace, setWorkspace] = createSignal<WorkspaceInfo | null>(null);
  const [searchQuery, setSearchQuery] = createSignal("");
  const [filterMode, setFilterMode] = createSignal<SessionFilterMode>("all");
  const actions = useSessionListActions(() => props.selectedSession, props.onSelect, refresh);

  createEffect(
    () => {},
    () => {
      void fetchWorkspace().then(setWorkspace);
    },
  );

  const filterLabel = (mode: SessionFilterMode): string => {
    const map: Record<SessionFilterMode, string> = {
      all: t.SESSION_FILTER_ALL,
      pinned: t.SESSION_FILTER_PINNED,
      running: t.SESSION_FILTER_RUNNING,
      waiting: t.SESSION_FILTER_WAITING,
    };
    return map[mode];
  };

  const orderedSessions = createMemo(() => {
    const sorted = sortSessionsWithPins(sessions(), actions.pinned());
    return filterSessions(sorted, searchQuery(), filterMode(), labelOf, statusOf, actions.pinned());
  });

  return (
    <Show
      when={props.show}
      fallback={
        <aside class="flex h-full w-full flex-col gap-2 overflow-hidden border-r border-line p-3" aria-label={t.ARIA_SESSION_LIST}>
          <div class="flex items-center justify-between gap-1">
            <h2 class="min-w-0 truncate text-sm font-semibold text-ink-soft">{t.TITLE_SESSION}</h2>
            <div class="flex shrink-0 items-center gap-1">
              <Button variant="quiet" ariaLabel={t.SESSION_ARCHIVED_BTN} onClick={() => void actions.openArchive()}>
                {t.SESSION_ARCHIVED_BTN}
              </Button>
              <Button variant="quiet" ariaLabel={t.BTN_NEW_SESSION} onClick={props.onCreate}>
                {t.BTN_NEW_SESSION}
              </Button>
              <Button variant="quiet" ariaLabel={t.BTN_TOGGLE_CLOSE} onClick={props.onToggle}>
                {t.BTN_TOGGLE_CLOSE}
              </Button>
            </div>
          </div>
          <Show when={workspace()}>
            {(ws) => (
              <div class="shrink-0 truncate rounded-[var(--radius-control)] border border-line bg-surface-raised px-2 py-1 text-[11px] leading-snug text-ink-soft" title={ws().current.root}>
                <span class="mr-1 text-ink-muted">{t.WORKSPACE_LABEL}:</span>
                {ws().current.name}
              </div>
            )}
          </Show>
          <input
            type="text"
            value={searchQuery()}
            placeholder={t.SESSION_SEARCH_PLACEHOLDER}
            class="shrink-0 rounded-[var(--radius-control)] border border-line bg-surface px-2 py-1 text-xs text-ink outline-none focus:border-accent"
            onInput={(e) => setSearchQuery(e.currentTarget.value)}
          />
          <div class="flex shrink-0 flex-wrap gap-1">
            <For each={FILTER_MODES}>
              {(mode) => (
                <button
                  type="button"
                  class={`rounded px-1.5 py-0.5 text-[11px] ${
                    filterMode() === mode ? "bg-accent text-white" : "bg-surface-raised text-ink-soft hover:text-ink"
                  }`}
                  onClick={() => setFilterMode(mode)}
                >
                  {filterLabel(mode)}
                </button>
              )}
            </For>
          </div>
          <Show when={loading()} fallback={
            <Show when={orderedSessions().length > 0} fallback={<p class="text-xs text-ink-muted">{t.SESSION_EMPTY}</p>}>
              <ul class="flex flex-col gap-1 overflow-y-auto">
                <For each={orderedSessions()}>
                  {(id) => (
                    <SessionRow
                      id={id}
                      label={labelOf(id)}
                      status={statusOf(id)}
                      selected={props.selectedSession === id}
                      pinned={actions.pinned().includes(id)}
                      editing={actions.editingId() === id}
                      onSelect={props.onSelect}
                      onStartRename={actions.setEditingId}
                      onCommitRename={(sid, next) => void actions.commitRename(sid, next)}
                      onCancelRename={() => actions.setEditingId(null)}
                      onCopyId={(sid) => void actions.copyId(sid)}
                      onTogglePin={actions.togglePin}
                      onFork={(sid) => void actions.fork(sid)}
                      onArchive={(sid) => void actions.archive(sid)}
                    />
                  )}
                </For>
              </ul>
            </Show>
          }>
            <p class="text-xs text-ink-muted">{t.SESSION_LOADING}</p>
          </Show>
          <ArchivedSessionsModal
            open={actions.archiveOpen()}
            items={actions.archivedItems()}
            onRestore={(sid) => void actions.restore(sid)}
            onClose={() => actions.setArchiveOpen(false)}
          />
        </aside>
      }
    >
      <div class="flex h-full w-full items-center justify-center border-line p-1">
        <Button variant="quiet" ariaLabel={t.BTN_TOGGLE_OPEN} onClick={props.onToggle}>
          {t.BTN_TOGGLE_OPEN}
        </Button>
      </div>
    </Show>
  );
};
