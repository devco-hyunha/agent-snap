// 우측 패널 탭 막대(5탭 전환 담당)
import { For } from "@solidjs/web";
import { Tabs } from "@kobalte/core/tabs";
import { getLocale } from "../../constants/locale";
import type { SidePanelTab } from "../../types/layout.types";
import type { SidePanelTabsProps } from "./side-panel-tabs.types";

// 우측 패널 탭 고정 표시 순서(파일 → 변경 → 터미널 → 브라우저 → 사이드)
const TAB_ORDER: readonly SidePanelTab[] = ["files", "changes", "terminal", "browser", "chat"];

/** 5탭 막대 렌더 및 활성 탭 전환 요청 */
export const SidePanelTabs = (props: SidePanelTabsProps) => {
  const t = getLocale();
  const labels: Record<SidePanelTab, string> = {
    files: t.TAB_PANEL_FILES,
    changes: t.TAB_PANEL_CHANGES,
    terminal: t.TAB_PANEL_TERMINAL,
    browser: t.TAB_PANEL_BROWSER,
    chat: t.TAB_PANEL_CHAT,
  };
  return (
    <Tabs
      value={props.activeTab}
      // Kobalte는 onChange를 string으로만 typing. 값은 위 TAB_ORDER 트리거에서 온다.
      onChange={(value) => props.onSelectTab(value as SidePanelTab)}
      class="flex flex-col"
    >
      <Tabs.List aria-label={t.ARIA_PANEL_TABS} class="grid shrink-0 grid-cols-5 gap-0.5 border-b border-line">
        <For each={TAB_ORDER}>
          {(tab) => (
            <Tabs.Trigger
              value={tab}
              title={labels[tab]}
              class="min-w-0 truncate px-1 py-1 text-center text-[11px] text-ink-muted aria-selected:border-b-2 aria-selected:border-ink aria-selected:text-ink"
            >
              {labels[tab]}
            </Tabs.Trigger>
          )}
        </For>
      </Tabs.List>
    </Tabs>
  );
};