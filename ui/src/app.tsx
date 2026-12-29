// 앱 조립 뷰(3분할 그리드 열 계산 및 핸들·패널 배선)
import { createChatSearchStore } from "./state/chat/search.ts";
import { createSession } from "./state/session/session-store.ts";
import { useAppChannel } from "./state/app/use-app-channel.ts";
import { useAppChrome } from "./state/app/use-app-chrome.ts";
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
import { ToastContainer } from "./components/toast/toast-container";
import type { AppProps } from "./types/app.types";

export const App = (props: AppProps) => {
  const t = getLocale();
  const { store } = props;
  const { channel, promptStore, refreshHistory, tokenStats } = useAppChannel(store);
  const { paletteStore, settingsStore, settingsOpen, setSettingsOpen, quickOpen, setQuickOpen, openQuickFile } = useAppChrome(store);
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
    <div class="h-screen w-screen overflow-hidden bg-surface text-ink" style={{ "--resize-cursor": RESIZE_HANDLE_CURSOR }}>
      <div class="grid h-full w-full overflow-hidden" style={{ "grid-template-columns": columns() }}>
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
            promptTokens={tokenStats().promptTokens}
            contextWindow={tokenStats().contextWindow}
          />
          <PromptInput
            store={promptStore}
            sessionId={store.layout.selectedSession ?? ""}
            onHistoryRefresh={refreshHistory}
            onClearChat={() => channel().store.clearRows()}
          />
        </div>
        <ResizeHandle side="right" width={store.layout.rightWidth} collapsed={store.layout.rightCollapsed} onResize={store.resizeRight} />
        <SidePanel
          show={store.layout.rightCollapsed}
          onToggle={() => store.toggleRightCollapsed()}
          activeTab={store.layout.rightPanelTab}
          onSelectTab={store.selectPanelTab}
          getSessionId={() => store.layout.selectedSession ?? ""}
          onSendToChat={(text) => promptStore.setText(text)}
        />
      </div>
      <ToastContainer />
      <CommandPalette store={paletteStore} />
      <QuickOpenModal open={quickOpen()} onSelect={openQuickFile} onClose={() => setQuickOpen(false)} />
      <ModalShell open={settingsOpen()} ariaLabel={t.ARIA_SETTINGS_DIALOG} onClose={() => setSettingsOpen(false)} panelClass="min-w-80 p-2">
        <Settings store={settingsStore} />
      </ModalShell>
    </div>
  );
};
