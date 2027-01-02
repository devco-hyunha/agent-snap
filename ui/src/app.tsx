// 앱 조립 뷰(3분할 그리드 열 계산 및 핸들·패널 배선)
import { Show, createEffect, createSignal } from "solid-js";
import { downloadTextFile, formatChatAsMarkdown } from "./state/chat/export.ts";
import { createChatSearchStore } from "./state/chat/search.ts";
import { createSession } from "./state/session/session-store.ts";
import { useAppChannel } from "./state/app/use-app-channel.ts";
import { useAppChrome } from "./state/app/use-app-chrome.ts";
import { getStartupStatus, retryStartup } from "./services/auth.ts";
import { listenOpenWorkspaceEvent, openExternalLink, saveTextWithDialog } from "./services/native.ts";
import { registerWorkspace, switchWorkspace } from "./services/workspace.ts";
import type { StartupStatusInfo } from "./services/types.ts";
import { StartupErrorView } from "./components/common/startup-error-view.tsx";
import { getLocale } from "./constants/locale";
import { COLLAPSED_RAIL_WIDTH } from "./constants/layout.constants.ts";
import { RESIZE_HANDLE_CURSOR, RESIZE_HANDLE_PX } from "./constants/resize.constants.ts";
import { ChatSearch } from "./components/chat/chat-search.tsx";
import { ChatView } from "./components/chat/chat-view.tsx";
import { PromptInput } from "./components/prompt/prompt-input.tsx";
import { ResizeHandle } from "./components/layout/resize-handle";
import { SidePanel } from "./components/layout/side-panel";
import { SessionList } from "./components/session/session-list";
import { CommandPalette } from "./components/command-palette/command-palette";
import { QuickOpenModal } from "./components/files/quick-open-modal";
import { Settings } from "./components/settings/settings";
import { ModalShell } from "./components/common/modal-shell";
import { ShortcutsHelpModal } from "./components/shortcuts/shortcuts-help-modal";
import { ToastContainer } from "./components/toast/toast-container";
import type { AppProps } from "./types/app.types";

export const App = (props: AppProps) => {
  const t = getLocale();
  const { store } = props;
  const [startup, setStartup] = createSignal<StartupStatusInfo | null>(null);
  const [retryingStartup, setRetryingStartup] = createSignal(false);
  createEffect(
    () => {},
    () => {
      void getStartupStatus().then(setStartup);
      let unlisten: (() => void) | undefined;
      void listenOpenWorkspaceEvent((path) => {
        void registerWorkspace(path)
          .then(() => switchWorkspace(path))
          .then(() => window.location.reload());
      }).then((fn) => {
        unlisten = fn;
      });
      const handleLinkClick = (event: MouseEvent): void => {
        const anchor = (event.target as HTMLElement | null)?.closest("a");
        const href = anchor?.getAttribute("href");
        if (href && /^https?:\/\//i.test(href)) {
          event.preventDefault();
          void openExternalLink(href);
        }
      };
      window.addEventListener("click", handleLinkClick);
      return () => {
        unlisten?.();
        window.removeEventListener("click", handleLinkClick);
      };
    },
  );
  const handleRetryStartup = async (): Promise<void> => {
    setRetryingStartup(true);
    try {
      const next = await retryStartup();
      setStartup(next);
      if (next.ok) window.location.reload();
    } finally {
      setRetryingStartup(false);
    }
  };
  const { channel, promptStore, refreshHistory, tokenStats } = useAppChannel(store);
  const {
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
  } = useAppChrome(store, () => {
    if (promptStore.state.isRunning) void promptStore.interrupt();
  });
  const searchStore = createChatSearchStore(() => channel().store.state.rows);
  const seam = `${RESIZE_HANDLE_PX}px`;

  const columns = () => {
    const left = store.layout.leftCollapsed ? `${COLLAPSED_RAIL_WIDTH}px` : `${store.layout.leftWidth}px`;
    const right = store.layout.rightCollapsed ? `${COLLAPSED_RAIL_WIDTH}px` : `${store.layout.rightWidth}px`;
    const leftSeam = store.layout.leftCollapsed ? "0px" : seam;
    const rightSeam = store.layout.rightCollapsed ? "0px" : seam;
    return `${left} ${leftSeam} minmax(0, 1fr) ${rightSeam} ${right}`;
  };

  return (
    <Show
      when={!startup() || startup()?.ok}
      fallback={
        <StartupErrorView
          status={startup() ?? { ok: false, error: "", config_dir: "", https: false }}
          retrying={retryingStartup()}
          onRetry={() => void handleRetryStartup()}
        />
      }
    >
    <div class="flex h-screen w-screen flex-col overflow-hidden bg-surface text-ink" style={{ "--resize-cursor": RESIZE_HANDLE_CURSOR }}>
      <Show when={startup()?.https}>
        <div class="shrink-0 border-b border-line bg-surface-raised px-3 py-1 text-[11px] text-ink-soft">
          {t.HTTPS_CA_NOTICE}
        </div>
      </Show>
      <div class="grid min-h-0 flex-1 w-full overflow-hidden" style={{ "grid-template-columns": columns() }}>
        <SessionList
          show={store.layout.leftCollapsed}
          onToggle={() => store.toggleLeftCollapsed()}
          selectedSession={store.layout.selectedSession}
          onSelect={(id) => store.selectSession(id)}
          onCreate={() => void createSession().then(store.selectSession)}
        />
        <ResizeHandle side="left" width={store.layout.leftWidth} collapsed={store.layout.leftCollapsed} onResize={store.resizeLeft} />
        <div class="flex h-full flex-col overflow-hidden">
          <ChatSearch store={searchStore} />
          <ChatView
            store={channel().store}
            promptStore={promptStore}
            searchStore={searchStore}
            sessionId={store.layout.selectedSession ?? ""}
            onSelectSession={(id) => store.selectSession(id)}
            onHistoryRefresh={refreshHistory}
            onReconnectStream={() => channel().port.nudge()}
            promptTokens={tokenStats().promptTokens}
            contextWindow={tokenStats().contextWindow}
          />
          <PromptInput
            store={promptStore}
            sessionId={store.layout.selectedSession ?? ""}
            onHistoryRefresh={refreshHistory}
            onClearChat={() => channel().store.clearRows()}
            onNewSession={openNewSession}
            onOpenDiff={() => {
              if (store.layout.rightCollapsed) store.toggleRightCollapsed();
              store.selectPanelTab("changes");
            }}
            onExportChat={() => {
              const sid = store.layout.selectedSession || "session";
              const filename = `${sid}.md`;
              const content = formatChatAsMarkdown(sid, channel().store.state.rows);
              void saveTextWithDialog(filename, content).then((saved) => {
                if (!saved) {
                  downloadTextFile(filename, content, "text/markdown;charset=utf-8");
                }
              });
            }}
          />
        </div>
        <ResizeHandle side="right" width={store.layout.rightWidth} collapsed={store.layout.rightCollapsed} onResize={store.resizeRight} />
        <SidePanel
          show={store.layout.rightCollapsed}
          onToggle={() => store.toggleRightCollapsed()}
          activeTab={store.layout.rightPanelTab}
          onSelectTab={store.selectPanelTab}
          getSessionId={() => store.layout.selectedSession ?? ""}
          onSendToChat={(text) => {
            const prev = promptStore.state.text;
            promptStore.setText(prev.trim().length > 0 ? `${prev}\n${text}` : text);
          }}
          onAttachTerminal={(snapshot) =>
            promptStore.addContextItem({
              id: `terminal:${Date.now()}`,
              label: "@terminal",
              payload:
                snapshot.length > 0
                  ? { type: "terminal", snapshot }
                  : { type: "terminal", tail_lines: 120 },
            })
          }
        />
      </div>
      <ToastContainer />
      <CommandPalette store={paletteStore} />
      <QuickOpenModal open={quickOpen()} onSelect={openQuickFile} onClose={() => setQuickOpen(false)} />
      <ShortcutsHelpModal open={shortcutsHelpOpen()} onClose={() => setShortcutsHelpOpen(false)} />
      <ModalShell open={settingsOpen()} ariaLabel={t.ARIA_SETTINGS_DIALOG} onClose={() => setSettingsOpen(false)} panelClass="min-w-80 p-2">
        <Settings store={settingsStore} />
      </ModalShell>
    </div>
    </Show>
  );
};
