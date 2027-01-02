// 우측 패널 터미널 다중 탭(탭 추가·전환·닫기 및 각 탭 독립 PTY 세션 유지).
import { For, Show, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import {
  MAX_TERMINAL_TABS,
  addTerminalTab,
  closeTerminalTab,
  createInitialTerminalTabs,
  selectTerminalTab,
} from "../../state/terminal/terminal-tabs-state";
import { TerminalView } from "./terminal-view";
import type { TerminalTabsProps } from "./terminal-tabs.types";

export const TerminalTabs = (props: TerminalTabsProps) => {
  const t = getLocale();
  const [state, setState] = createSignal(createInitialTerminalTabs());

  const handleAddTab = (): void => {
    setState((prev) => addTerminalTab(prev));
  };

  const handleSelectTab = (id: number): void => {
    setState((prev) => selectTerminalTab(prev, id));
  };

  const handleCloseTab = (id: number): void => {
    setState((prev) => closeTerminalTab(prev, id));
  };

  return (
    <div class="flex h-full w-full flex-col overflow-hidden">
      <div class="flex shrink-0 items-center gap-1 border-b border-line pb-1 text-xs">
        <For each={state().tabs}>
          {(id) => (
            <div
              class={`flex items-center gap-1 rounded px-2 py-0.5 ${
                state().activeId === id
                  ? "bg-accent text-white"
                  : "bg-surface-raised text-ink-soft hover:text-ink"
              }`}
            >
              <button type="button" onClick={() => handleSelectTab(id)}>
                {`${t.TERMINAL_TAB_PREFIX} ${id}`}
              </button>
              <Show when={state().tabs.length > 1}>
                <button
                  type="button"
                  aria-label={t.TERMINAL_CLOSE_TAB}
                  class="opacity-75 hover:opacity-100"
                  onClick={() => handleCloseTab(id)}
                >
                  ×
                </button>
              </Show>
            </div>
          )}
        </For>
        <Show when={state().tabs.length < MAX_TERMINAL_TABS}>
          <button
            type="button"
            aria-label={t.TERMINAL_NEW_TAB}
            class="rounded border border-line px-1.5 py-0.5 text-ink-soft hover:text-ink"
            onClick={handleAddTab}
          >
            +
          </button>
        </Show>
      </div>
      <div class="relative min-h-0 flex-1">
        <For each={state().tabs}>
          {(id) => (
            <div class={state().activeId === id ? "h-full w-full" : "hidden"}>
              <TerminalView onAttachTerminal={props.onAttachTerminal} />
            </div>
          )}
        </For>
      </div>
    </div>
  );
};
