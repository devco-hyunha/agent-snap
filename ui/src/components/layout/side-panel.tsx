// 우측 패널. 펼쳐질 때는 열을 채우고 탭 막대를 띄우고, 접힐 때는 접기 버튼만 그린다.
import { Show } from "@solidjs/web";
import { createEffect, createSignal } from "solid-js";
import { CollapsedRail } from "../common/collapsed-rail";
import { CollapseButton } from "../common/collapse-button";
import { SidePanelTabs } from "./side-panel-tabs";
import { TerminalView } from "../terminal/terminal-view";
import { FilesPanel } from "../files/files-panel";
import { ChangesPanel } from "../diff/changes-panel";
import { SideChatPanel } from "../side-chat/side-chat-panel";
import { BrowserPanel } from "../browser/browser-panel";
import { getLocale } from "../../constants/locale";
import type { SidePanelTab } from "../../types/layout.types";
import type { SidePanelProps } from "./side-panel.types";

/**
 * 우측 패널을 그린다. 펼쳐진 상태에서는 제목·탭 막대·내용을, 접힌 상태에서는 접기 버튼 레일만 보여준다.
 *
 * @param props - 접기 상태·토글 액션과 활성 탭·탭 전환 액션
 * @returns 우측 패널
 */
export const SidePanel = (props: SidePanelProps) => {
  const t = getLocale();
  const [visited, setVisited] = createSignal<Partial<Record<SidePanelTab, boolean>>>({});

  // 방문한 탭은 언마운트하지 않고 숨김 처리해 PTY·브라우저·파일 트리 상태를 유지한다.
  createEffect(
    () => props.activeTab,
    (tab) => {
      setVisited((prev) => (prev[tab] ? prev : { ...prev, [tab]: true }));
    },
  );

  const isVisited = (tab: SidePanelTab) => props.activeTab === tab || Boolean(visited()[tab]);
  const tabClass = (tab: SidePanelTab) =>
    props.activeTab === tab ? "flex-1 min-h-0" : "hidden";

  return (
    <Show when={props.show} fallback={
      <aside class="flex h-full w-full flex-col gap-2 overflow-hidden border-l border-line p-3" aria-label={t.ARIA_PANEL}>
        <div class="flex items-center justify-between">
          <h2 class="text-sm font-semibold text-ink-soft">{t.TITLE_PANEL}</h2>
          <CollapseButton show={props.show} onToggle={props.onToggle} />
        </div>
        <SidePanelTabs activeTab={props.activeTab} onSelectTab={props.onSelectTab} />
        <Show when={isVisited("terminal")}>
          <div class={tabClass("terminal")}>
            <TerminalView />
          </div>
        </Show>
        <Show when={isVisited("files")}>
          <div class={tabClass("files")}>
            <FilesPanel />
          </div>
        </Show>
        <Show when={isVisited("changes")}>
          <div class={tabClass("changes")}>
            <ChangesPanel getSessionId={props.getSessionId} />
          </div>
        </Show>
        <Show when={isVisited("chat")}>
          <div class={tabClass("chat")}>
            <SideChatPanel getSessionId={props.getSessionId} />
          </div>
        </Show>
        <Show when={isVisited("browser")}>
          <div class={tabClass("browser")}>
            <BrowserPanel />
          </div>
        </Show>
      </aside>
    }>
      <CollapsedRail show={props.show} onToggle={props.onToggle} />
    </Show>
  );
};