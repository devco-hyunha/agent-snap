// 앱 단축키 표. 키 등록을 한 곳에 모으고 입력란 포커스 중에는 단축키가 먹지 않는다.
import { createShortcuts } from "./engine/create-shortcuts.ts";
import type { ShortcutsApi } from "./shortkey.types.ts";

export interface AppShortcutBindings {
  onToggleLeft: () => void;
  onToggleRight: () => void;
  onSearch: () => void;
  onOpenPalette: () => void;
}

/**
 * 앱 전역 단축키를 엔진에 등록하고 시작한다.
 *
 * @param bindings - 실행할 액션
 * @returns 엔진 정리를 위한 짧은 손잡이
 */
export const bindAppShortcuts = (bindings: AppShortcutBindings): ShortcutsApi => {
  const shortcuts = createShortcuts();
  shortcuts
    .add({ mask: "ctrl+shift+p", handler: bindings.onOpenPalette, preventDefault: true })
    .add({ mask: "ctrl+f", handler: bindings.onSearch, preventDefault: true })
    .add({ mask: "ctrl+shift+l", handler: bindings.onToggleLeft })
    .add({ mask: "ctrl+shift+r", handler: bindings.onToggleRight });
  return shortcuts.start();
};