// 앱 단축키 표. 키 등록을 한 곳에 모으고 입력란 포커스 중에는 단축키 차단.
import { createShortcuts } from "./engine/create-shortcuts.ts";
import type { ShortcutsApi } from "./shortkey.types.ts";
import type { AppShortcutBindings } from "./app-bindings.types.ts";
import type { SidePanelTab } from "../../types/layout.types.ts";

const PANEL_TAB_ORDER: readonly SidePanelTab[] = ["files", "changes", "terminal", "browser", "chat"];

/** 앱 전역 단축키를 엔진에 등록하고 시작. */
export const bindAppShortcuts = (bindings: AppShortcutBindings): ShortcutsApi => {
  const shortcuts = createShortcuts();
  shortcuts
    .add({ mask: "ctrl+shift+p", handler: bindings.onOpenPalette, preventDefault: true })
    .add({ mask: "ctrl+f", handler: bindings.onSearch, preventDefault: true })
    .add({ mask: "ctrl+shift+l", handler: bindings.onToggleLeft })
    .add({ mask: "ctrl+shift+r", handler: bindings.onToggleRight });

  if (bindings.onNewSession) {
    shortcuts.add({ mask: "ctrl+n", handler: bindings.onNewSession, preventDefault: true });
  }
  if (bindings.onOpenSettings) {
    shortcuts.add({ mask: "ctrl+,", handler: bindings.onOpenSettings, preventDefault: true });
  }
  if (bindings.onShowHelp) {
    shortcuts.add({ mask: "ctrl+/", handler: bindings.onShowHelp, preventDefault: true });
  }
  if (bindings.onInterrupt) {
    shortcuts.add({ mask: "esc", handler: bindings.onInterrupt, enableInInput: true });
  }
  if (bindings.onSelectPanelTab) {
    const selectTab = bindings.onSelectPanelTab;
    PANEL_TAB_ORDER.forEach((tab, idx) => {
      shortcuts.add({
        mask: `ctrl+${idx + 1}`,
        handler: () => selectTab(tab),
        preventDefault: true,
      });
    });
  }
  return shortcuts.start();
};
