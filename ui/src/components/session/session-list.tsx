// 좌측 세션 목록. 목록은 세션 store에서, 선택은 레이아웃 store 정본에서 읽는다.
import { For, Show } from "solid-js";
import { Button } from "@kobalte/core/button";
import { getLocale } from "../../constants/locale";
import { useSessions } from "../../state/session/session-store";
import { useToast } from "../../state/toast/toast";
import { archiveSession, renameSession } from "../../state/session/session-actions";
import type { SessionListProps } from "../../types/session-list.types";

export const SessionList = (props: SessionListProps) => {
  const t = getLocale();
  const { sessions, loading, refresh } = useSessions();
  const toast = useToast();

  const handleSelect = (id: string): void => {
    props.onSelect(id);
  };

  const handleRename = async (id: string) => {
    const next = window.prompt(t.SESSION_RENAME_PROMPT, id);
    if (next === null || next.trim().length === 0) return;
    await renameSession(id, next.trim());
    toast.showInfo(t.SESSION_RENAMED);
    await refresh();
  };

  const handleArchive = async (id: string) => {
    if (!window.confirm(t.SESSION_ARCHIVE_CONFIRM)) return;
    await archiveSession(id);
    if (props.selectedSession === id) props.onSelect("");
    toast.showInfo(t.SESSION_ARCHIVED);
    await refresh();
  };

  return (
    <Show when={props.show} fallback={
      <aside class="flex h-full w-full flex-col gap-2 overflow-hidden border-r border-line p-3" aria-label={t.ARIA_SESSION_LIST}>
        <div class="flex items-center justify-between">
          <h2 class="text-sm font-semibold text-ink-soft">{t.TITLE_SESSION}</h2>
          <div class="flex items-center gap-1">
            <Button
              class="rounded px-1 text-xs text-ink-muted"
              aria-label={t.BTN_NEW_SESSION}
              onClick={props.onCreate}
            >
              {t.BTN_NEW_SESSION}
            </Button>
            <Button
              class="rounded px-1 text-xs text-ink-muted"
              aria-label={props.show ? t.BTN_TOGGLE_OPEN : t.BTN_TOGGLE_CLOSE}
              onClick={props.onToggle}
            >
              {props.show ? t.BTN_TOGGLE_OPEN : t.BTN_TOGGLE_CLOSE}
            </Button>
          </div>
        </div>
        <Show when={loading()} fallback={
          <Show when={sessions().length > 0} fallback={
            <p class="text-xs text-ink-muted">{t.SESSION_EMPTY}</p>
          }>
            <ul class="flex flex-col gap-1 overflow-y-auto">
              <For each={sessions()}>
                {(id) => (
                  <li class="flex items-center gap-1">
                    <Button
                      class={`flex-1 rounded px-2 py-1 text-left text-xs transition-colors ${
                        props.selectedSession === id
                          ? "bg-ink-soft text-surface"
                          : "text-ink hover:bg-line"
                      }`}
                      onClick={() => handleSelect(id)}
                    >
                      {id}
                    </Button>
                    <Button
                      class="rounded px-1 text-xs text-ink-muted"
                      aria-label={t.BTN_RENAME_SESSION}
                      onClick={() => void handleRename(id)}
                    >
                      {t.BTN_RENAME_SESSION}
                    </Button>
                    <Button
                      class="rounded px-1 text-xs text-ink-muted"
                      aria-label={t.BTN_ARCHIVE_SESSION}
                      onClick={() => void handleArchive(id)}
                    >
                      {t.BTN_ARCHIVE_SESSION}
                    </Button>
                  </li>
                )}
              </For>
            </ul>
          </Show>
        }>
          <p class="text-xs text-ink-muted">{t.SESSION_LOADING}</p>
        </Show>
      </aside>
    }>
      <div class="flex h-full w-full items-center justify-center border-line p-1">
        <Button
          class="rounded px-1 text-xs text-ink-muted"
          aria-label={props.show ? t.BTN_TOGGLE_OPEN : t.BTN_TOGGLE_CLOSE}
          onClick={props.onToggle}
        >
          {props.show ? t.BTN_TOGGLE_OPEN : t.BTN_TOGGLE_CLOSE}
        </Button>
      </div>
    </Show>
  );
};