// 앱 조립 뷰. 3분할 그리드 열을 레이아웃 상태에서 계산하고 핸들·패널에 배선한다.
import { createEffect, createSignal, onCleanup } from "solid-js";
import { createStreamStore } from "./state/chat/stream";
import { createStreamPort } from "./state/chat/stream/port.ts";
import { getServerToken } from "./services/auth";
import { deleteJson, postJson, putJson } from "./services/http.ts";
import { fetchSessionHistory } from "./services/session-history.ts";
import { createPromptStore } from "./state/prompt/prompt.ts";
import { createSession, refreshSessions } from "./state/session/session-store.ts";
import { getLocale } from "./constants/locale";
import { CHAT_SEARCH_INPUT_SELECTOR } from "./constants/chat.constants.ts";
import { COLLAPSED_RAIL_WIDTH } from "./constants/layout.constants.ts";
import { RESIZE_HANDLE_CURSOR, RESIZE_HANDLE_PX } from "./constants/resize.constants.ts";
import { ChatSearch } from "./components/chat/chat-search.tsx";
import { createChatSearchStore } from "./state/chat/search.ts";
import { ChatView } from "./components/chat/chat-view.tsx";
import { PromptInput } from "./components/prompt/prompt-input.tsx";
import { ResizeHandle } from "./components/layout/resize-handle";
import { SidePanel } from "./components/layout/side-panel";
import { SessionList } from "./components/session/session-list";
import { CommandPalette } from "./components/command-palette/command-palette";
import { createCommandPaletteStore } from "./state/command-palette/palette";
import { Settings } from "./components/settings/settings";
import { createSettingsStore } from "./state/settings/settings";
import { bindAppShortcuts } from "./components/shortcuts/app-bindings";
import { ModalShell } from "./components/common/modal-shell";
import { ToastContainer } from "./components/toast/toast-container";
import type { AppProps } from "./types/app.types";

/**
 * 앱 조립 뷰. 3분할 그리드 열을 레이아웃 상태에서 계산하고 핸들·패널에 배선한다.
 *
 * @param props - 레이아웃 상태 store
 * @returns 조립 뷰
 */
export const App = (props: AppProps) => {
  const t = getLocale();
  const { store } = props;
  let appliedRowCount = 0;
  const promptStore = createPromptStore({
    sessionId: () => store.layout.selectedSession ?? "",
    send: postJson,
    sendPut: putJson,
    sendDelete: deleteJson,
    onOptimisticUser: (clientId, text, attachmentCount) => {
      channel().store.pushOptimisticUser(clientId, text, attachmentCount);
    },
    onOptimisticFailed: (clientId) => {
      channel().store.markOptimisticFailed(clientId);
    },
    nudgeStream: () => {
      channel().port.nudge();
    },
  });
  const seam = `${RESIZE_HANDLE_PX}px`;

  const makeChannel = () => {
    const streamStore = createStreamStore();
    return {
      store: streamStore,
      port: createStreamPort(streamStore, getServerToken, () => promptStore.state.isRunning),
    };
  };
  const [channel, setChannel] = createSignal(makeChannel());
  const searchStore = createChatSearchStore(() => channel().store.state.rows);
  const paletteStore = createCommandPaletteStore();
  const settingsStore = createSettingsStore();
  const [settingsOpen, setSettingsOpen] = createSignal(false);

  // 팔레트 명령 표를 마운트 시점에 한 번 등록한다. 실행 대상은 레이아웃 액션만.
  // 컴포넌트 몸체에서의 스토어 쓰기는 [REACTIVE_WRITE_IN_OWNED_SCOPE]로 막히므로 이펙트 단계로 옮긴다.
  createEffect(
    () => {},
    () => {
      paletteStore.registerCommands([
        { id: "toggle-left", label: t.PALETTE_TOGGLE_LEFT, action: () => store.toggleLeftCollapsed() },
        { id: "toggle-right", label: t.PALETTE_TOGGLE_RIGHT, action: () => store.toggleRightCollapsed() },
        { id: "new-session", label: t.PALETTE_NEW_SESSION, action: () => void createSession().then(store.selectSession) },
        { id: "open-settings", label: t.PALETTE_OPEN_SETTINGS, action: () => setSettingsOpen(true) },
      ]);
    },
  );

  // 설정 화면을 열 때 적용된 큐 깊이를 한 번 읽는다.
  createEffect(
    () => settingsOpen(),
    (open) => {
      if (open) void settingsStore.loadQueueDepth();
    },
  );

  // 세션 목록을 앱이 화면에 붙는 시점에 한 번 명시적으로 채운다.
  createEffect(
    () => {},
    () => {
      void refreshSessions();
    },
  );

  // 선택 세션 변경 이벤트를 받아 스트림을 새로 만들어 커서·행·큐 상태를 초기화하고 새 연결을 연다.
  // 반응형 쓰기 금지([REACTIVE_WRITE_IN_OWNED_SCOPE])로 createEffect 대신 store 이벤트 구독을 쓴다.
  const unbindSession = store.onSessionChange((sessionId) => {
    const previous = channel();
    const next = makeChannel();
    previous.port.close();
    appliedRowCount = 0;
    setChannel(next);
    promptStore.resetRunState();
    if (sessionId) {
      // 저장된 과거 턴을 먼저 복원하고 실시간 스트림을 이어 붙인다.
      void fetchSessionHistory(sessionId).then((turns) => {
        if (store.layout.selectedSession === sessionId) {
          next.store.hydrateHistory(turns);
        }
      });
      next.port.open(sessionId);
    }
  });
  onCleanup(unbindSession);
  onCleanup(() => channel().port.close());

  // 새로 쌓인 모든 스트림 이벤트를 프롬프트 store의 실행 상태·큐 개수에 반영한다.
  createEffect(
    () => channel().store.state.rows.length,
    () => {
      const rows = channel().store.state.rows;
      for (let index = appliedRowCount; index < rows.length; index += 1) {
        const row = rows[index];
        if (row) promptStore.applyStreamEvent(row.kind);
      }
      appliedRowCount = rows.length;
    },
  );

  const columns = () => {
    const left = store.layout.leftCollapsed ? `${COLLAPSED_RAIL_WIDTH}px` : `${store.layout.leftWidth}px`;
    const right = store.layout.rightCollapsed ? `${COLLAPSED_RAIL_WIDTH}px` : `${store.layout.rightWidth}px`;
    const leftSeam = store.layout.leftCollapsed ? "0px" : seam;
    const rightSeam = store.layout.rightCollapsed ? "0px" : seam;
    return `${left} ${leftSeam} minmax(0, 1fr) ${rightSeam} ${right}`;
  };

  // 창 크기가 바뀌면 열 짝을 창 폭에 다시 맞춥니다.
  const handleWindowResize = () => {
    store.fitToWindow();
  };
  window.addEventListener("resize", handleWindowResize);
  onCleanup(() => window.removeEventListener("resize", handleWindowResize));

  // 전역 단축키를 엔진에 한 번 등록하고, 앱이 내려갈 때 정리로 끊는다.
  const shortcuts = bindAppShortcuts({
    onOpenPalette: () => paletteStore.open(),
    onSearch: () => document.querySelector<HTMLInputElement>(CHAT_SEARCH_INPUT_SELECTOR)?.focus(),
    onToggleLeft: () => store.toggleLeftCollapsed(),
    onToggleRight: () => store.toggleRightCollapsed(),
  });
  onCleanup(() => shortcuts.stop());

  return (
    <div
      class="h-screen w-screen overflow-hidden bg-surface text-ink"
      style={{ "--resize-cursor": RESIZE_HANDLE_CURSOR }}
    >
      <div class="grid h-full w-full overflow-hidden" style={{ "grid-template-columns": columns() }}>
        <SessionList
          show={store.layout.leftCollapsed}
          onToggle={() => store.toggleLeftCollapsed()}
          selectedSession={store.layout.selectedSession}
          onSelect={(id) => store.selectSession(id)}
          onCreate={() => void createSession().then(store.selectSession)}
        />
        <ResizeHandle
          side="left"
          width={store.layout.leftWidth}
          collapsed={store.layout.leftCollapsed}
          onResize={store.resizeLeft}
        />
        <div class="flex flex-col h-full overflow-hidden">
          <ChatSearch store={searchStore} />
          <ChatView store={channel().store} promptStore={promptStore} searchStore={searchStore} />
          <PromptInput
            store={promptStore}
            sessionId={store.layout.selectedSession ?? ""}
            onHistoryRefresh={() => {
              const sid = store.layout.selectedSession ?? "";
              if (sid) {
                void fetchSessionHistory(sid).then((turns) => {
                  if (store.layout.selectedSession === sid) {
                    channel().store.hydrateHistory(turns);
                  }
                });
              }
            }}
          />
        </div>
        <ResizeHandle
          side="right"
          width={store.layout.rightWidth}
          collapsed={store.layout.rightCollapsed}
          onResize={store.resizeRight}
        />
        <SidePanel
          show={store.layout.rightCollapsed}
          onToggle={() => store.toggleRightCollapsed()}
          activeTab={store.layout.rightPanelTab}
          onSelectTab={store.selectPanelTab}
          getSessionId={() => store.layout.selectedSession ?? ""}
        />
      </div>
      <ToastContainer />
      <CommandPalette store={paletteStore} />
      <ModalShell
        open={settingsOpen()}
        ariaLabel={t.ARIA_SETTINGS_DIALOG}
        onClose={() => setSettingsOpen(false)}
        panelClass="min-w-80 p-2"
      >
        <Settings store={settingsStore} />
      </ModalShell>
    </div>
  );
};
