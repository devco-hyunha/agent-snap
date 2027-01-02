// 전역 키보드 단축키 안내 모달.
import { For } from "solid-js";
import { getLocale } from "../../constants/locale";
import { ModalShell } from "../common/modal-shell";
import { Button } from "../common/button";
import type { ShortcutsHelpModalProps } from "./shortcuts-help-modal.types.ts";

export const ShortcutsHelpModal = (props: ShortcutsHelpModalProps) => {
  const t = getLocale();
  const rows = () => [
    { keys: "Ctrl + N", label: t.SHORTCUT_NEW_SESSION },
    { keys: "Ctrl + ,", label: t.SHORTCUT_OPEN_SETTINGS },
    { keys: "Esc", label: t.SHORTCUT_INTERRUPT },
    { keys: "Ctrl + 1~5", label: t.SHORTCUT_PANEL_TABS },
    { keys: "Ctrl + P", label: t.SHORTCUT_QUICK_OPEN },
    { keys: "Ctrl + Shift + P", label: t.SHORTCUT_PALETTE },
    { keys: "Ctrl + F", label: t.SHORTCUT_SEARCH_CHAT },
    { keys: "Ctrl + /", label: t.SHORTCUT_HELP },
  ];

  return (
    <ModalShell
      open={props.open}
      ariaLabel={t.SHORTCUTS_HELP_TITLE}
      onClose={props.onClose}
      panelClass="w-96 p-4"
    >
      <div class="mb-3 flex items-center justify-between">
        <h2 class="text-sm font-semibold text-ink">{t.SHORTCUTS_HELP_TITLE}</h2>
        <Button variant="quiet" onClick={props.onClose}>
          {t.BTN_CLOSE}
        </Button>
      </div>
      <ul class="flex flex-col gap-1.5 text-xs">
        <For each={rows()}>
          {(row) => (
            <li class="flex items-center justify-between border-b border-line/50 pb-1">
              <span class="text-ink-soft">{row.label}</span>
              <kbd class="rounded border border-line bg-surface-raised px-1.5 py-0.5 font-mono text-[11px] text-ink">
                {row.keys}
              </kbd>
            </li>
          )}
        </For>
      </ul>
    </ModalShell>
  );
};
