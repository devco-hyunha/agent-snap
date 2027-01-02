// 앱 단축키 바인딩 타입 정본.
import type { SidePanelTab } from "../../types/layout.types.ts";

export interface AppShortcutBindings {
  onToggleLeft: () => void;
  onToggleRight: () => void;
  onSearch: () => void;
  onOpenPalette: () => void;
  onNewSession?: () => void;
  onOpenSettings?: () => void;
  onInterrupt?: () => void;
  onSelectPanelTab?: (tab: SidePanelTab) => void;
  onShowHelp?: () => void;
}
