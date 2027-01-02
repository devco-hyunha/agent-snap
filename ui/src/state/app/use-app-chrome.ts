// 앱 크롬(팔레트·설정·단축키 안내·전역 단축키·창 리사이즈·초기 세션 조회) 배선 훅.
import { createEffect, createSignal, onCleanup } from "solid-js";
import { CHAT_SEARCH_INPUT_SELECTOR } from "../../constants/chat.constants.ts";
import { getLocale } from "../../constants/locale";
import { bindAppShortcuts } from "../../components/shortcuts/app-bindings";
import { createCommandPaletteStore } from "../command-palette/palette";
import { requestOpenFile } from "../files/quick-open.ts";
import { createSession, refreshSessions } from "../session/session-store.ts";
import { createSettingsStore } from "../settings/settings";
import type { LayoutStore } from "../../types/layout.types";

export const useAppChrome = (store: LayoutStore, onInterrupt?: () => void) => {
  const t = getLocale();
  const paletteStore = createCommandPaletteStore();
  const settingsStore = createSettingsStore();
  const [settingsOpen, setSettingsOpen] = createSignal(false);
  const [quickOpen, setQuickOpen] = createSignal(false);
  const [shortcutsHelpOpen, setShortcutsHelpOpen] = createSignal(false);

  const openNewSession = () => {
    void createSession().then(store.selectSession);
  };

  createEffect(
    () => {},
    () => {
      paletteStore.registerCommands([
        { id: "toggle-left", label: t.PALETTE_TOGGLE_LEFT, action: () => store.toggleLeftCollapsed() },
        { id: "toggle-right", label: t.PALETTE_TOGGLE_RIGHT, action: () => store.toggleRightCollapsed() },
        { id: "new-session", label: t.PALETTE_NEW_SESSION, action: openNewSession },
        { id: "open-settings", label: t.PALETTE_OPEN_SETTINGS, action: () => setSettingsOpen(true) },
        { id: "quick-open", label: t.QUICK_OPEN_TITLE, action: () => setQuickOpen(true) },
        { id: "shortcuts-help", label: t.SHORTCUTS_HELP_TITLE, action: () => setShortcutsHelpOpen(true) },
      ]);
      void refreshSessions();
    },
  );

  createEffect(
    () => settingsOpen(),
    (open) => {
      if (open) void settingsStore.loadQueueDepth();
    },
  );

  const handleWindowResize = () => store.fitToWindow();
  window.addEventListener("resize", handleWindowResize);
  onCleanup(() => window.removeEventListener("resize", handleWindowResize));

  const shortcuts = bindAppShortcuts({
    onOpenPalette: () => paletteStore.open(),
    onSearch: () => document.querySelector<HTMLInputElement>(CHAT_SEARCH_INPUT_SELECTOR)?.focus(),
    onToggleLeft: () => store.toggleLeftCollapsed(),
    onToggleRight: () => store.toggleRightCollapsed(),
    onNewSession: openNewSession,
    onOpenSettings: () => setSettingsOpen(true),
    onInterrupt,
    onShowHelp: () => setShortcutsHelpOpen((v) => !v),
    onSelectPanelTab: (tab) => {
      if (store.layout.rightCollapsed) store.toggleRightCollapsed();
      store.selectPanelTab(tab);
    },
  });
  onCleanup(() => shortcuts.stop());

  const handleGlobalKey = (e: KeyboardEvent) => {
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && e.key.toLowerCase() === "p") {
      e.preventDefault();
      setQuickOpen((v) => !v);
    }
  };
  window.addEventListener("keydown", handleGlobalKey);
  onCleanup(() => window.removeEventListener("keydown", handleGlobalKey));

  const openQuickFile = (path: string) => {
    if (store.layout.rightCollapsed) store.toggleRightCollapsed();
    store.selectPanelTab("files");
    requestOpenFile(path);
  };

  return {
    paletteStore,
    settingsStore,
    settingsOpen,
    setSettingsOpen,
    quickOpen,
    setQuickOpen,
    shortcutsHelpOpen,
    setShortcutsHelpOpen,
    openQuickFile,
    openNewSession,
  };
};
