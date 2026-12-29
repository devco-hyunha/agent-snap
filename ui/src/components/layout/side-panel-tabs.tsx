// 우측 패널 탭 막대. 5탭 전환만 맡고 각 탭 내용은 자기 모듈이 owns한다.
import { For } from "@solidjs/web";
import { Tabs } from "@kobalte/core/tabs";
import { getLocale } from "../../constants/locale";
import type { SidePanelTab } from "../../types/layout.types";
import type { SidePanelTabsProps } from "./side-panel-tabs.types";

// 탭 순서는 spec 1절 정본 순서(결정 91)라 임의 변경이 금지된다.
const TAB_ORDER: readonly SidePanelTab[] = ["files", "changes", "terminal", "browser", "chat"];

/**
 * 5탭 막대를 그린다. 트리거를 누르면 활성 탭 전환을 요청한다.
 *
 * @param props - 활성 탭과 전환 액션
 * @returns 탭 막대
 */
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
      <Tabs.List aria-label={t.ARIA_PANEL_TABS} class="flex shrink-0 overflow-x-auto border-b border-line">
        <For each={TAB_ORDER}>
          {(tab) => (
            <Tabs.Trigger
              value={tab}
              class="shrink-0 whitespace-nowrap px-2 py-1 text-xs text-ink-muted aria-selected:border-b-2 aria-selected:border-ink aria-selected:text-ink"
            >
              {labels[tab]}
            </Tabs.Trigger>
          )}
        </For>
      </Tabs.List>
    </Tabs>
  );
};