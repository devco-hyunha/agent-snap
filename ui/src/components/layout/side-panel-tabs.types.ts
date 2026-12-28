// 우측 패널 탭 막대가 받는 props. 활성 탭과 전환 액션만 받는다.
import type { SidePanelTab } from "../../types/layout.types";

export interface SidePanelTabsProps {
  activeTab: SidePanelTab;
  onSelectTab: (tab: SidePanelTab) => void;
}