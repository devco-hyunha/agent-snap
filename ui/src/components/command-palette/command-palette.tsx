// 커맨드 팔레트 UI. ModalShell 안에서 명령을 검색하고 실행한다.
import { For } from "solid-js";
import { TextField } from "@kobalte/core/text-field";
import { Button } from "../common/button";
import { getLocale } from "../../constants/locale";
import { ModalShell } from "../common/modal-shell";
import { isImeKeyEvent } from "../shortcuts/input/is-ime-event";
import type { CommandPaletteStore } from "../../types/command-palette.types";

export const CommandPalette = (props: { store: CommandPaletteStore }) => {
  const t = getLocale();
  const { store } = props;

  // 필터 정본은 스토어가 갖고, 화면 표시와 실행이 같은 목록을 쓴다.
  const filtered = () => store.getFiltered();

  const handleKeyDown = (event: KeyboardEvent) => {
    if (isImeKeyEvent(event)) return;
    if (event.key === "ArrowDown") {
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
    <ModalShell
      open={store.state.isOpen}
      ariaLabel={t.ARIA_COMMAND_PALETTE}
      onClose={store.close}
      align="top"
      panelClass="w-full max-w-md"
    >
      <div onKeyDown={handleKeyDown}>
        <TextField
          value={store.state.query}
          onChange={(value) => store.setQuery(value)}
        >
          <TextField.Input
            class="w-full rounded-t-[var(--radius-card)] border-b border-line bg-surface-overlay p-3 text-sm text-ink outline-none"
            placeholder={t.COMMAND_PALETTE_PLACEHOLDER}
            aria-label={t.COMMAND_PALETTE_PLACEHOLDER}
            autofocus
          />
        </TextField>
        <div class="max-h-64 overflow-y-auto">
          <For each={filtered()}>
            {(cmd) => (
              <Button
                variant="paletteRow"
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
    </ModalShell>
  );
};
