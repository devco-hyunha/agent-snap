// 커맨드 팔레트 UI. 명령을 검색하고 실행한다.
import { For, Show } from "solid-js";
import { Button } from "@kobalte/core/button";
import { TextField } from "@kobalte/core/text-field";
import { getLocale } from "../../constants/locale";
import { isImeKeyEvent } from "../shortcuts/input/is-ime-event";
import type { CommandPaletteStore } from "../../types/command-palette.types";

export const CommandPalette = (props: { store: CommandPaletteStore }) => {
  const t = getLocale();
  const { store } = props;

  // 필터 정본은 스토어가 갖고, 화면 표시와 실행이 같은 목록을 쓴다.
  const filtered = () => store.getFiltered();

  const handleKeyDown = (event: KeyboardEvent) => {
    if (isImeKeyEvent(event)) return;
    if (event.key === "Escape") {
      event.preventDefault();
      store.close();
    } else if (event.key === "ArrowDown") {
      event.preventDefault();
      store.selectNext();
    } else if (event.key === "ArrowUp") {
      event.preventDefault();
      store.selectPrev();
    } else if (event.key === "Enter") {
      event.preventDefault();
      store.execute();
    }
  };

  return (
    <Show when={store.state.isOpen}>
      <div
        class="fixed inset-0 z-50 flex items-start justify-center bg-black/50 pt-20"
        onClick={store.close}
      >
        <div
          class="w-full max-w-md rounded-lg bg-surface shadow-lg"
          onClick={(e) => e.stopPropagation()}
          onKeyDown={handleKeyDown}
        >
          <TextField
            value={store.state.query}
            onChange={(value) => store.setQuery(value)}
          >
            <TextField.Input
              class="w-full rounded-t-lg border-b border-line bg-surface p-3 text-sm text-ink outline-none"
              placeholder={t.COMMAND_PALETTE_PLACEHOLDER}
              aria-label={t.COMMAND_PALETTE_PLACEHOLDER}
              autofocus
            />
          </TextField>
          <div class="max-h-64 overflow-y-auto">
            <For each={filtered()}>
              {(cmd, index) => (
                <Button
                  class={`w-full px-3 py-2 text-left text-sm text-ink ${
                    index() === store.state.selectedIndex
                      ? "bg-line"
                      : "hover:bg-line/50"
                  }`}
                  onClick={() => {
                    store.setQuery("");
                    cmd.action();
                    store.close();
                  }}
                >
                  {cmd.label}
                </Button>
              )}
            </For>
          </div>
        </div>
      </div>
    </Show>
  );
};