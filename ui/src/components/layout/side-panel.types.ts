// 우측 패널이 받는 props. 접기 버튼 props를 재사용하고 활성 탭·전환 액션을 더한다.
import type { SidePanelTab } from "../../types/layout.types";
import type { CollapseButtonProps } from "../common/button.types";

export interface SidePanelProps extends CollapseButtonProps {
  activeTab: SidePanelTab;
  onSelectTab: (tab: SidePanelTab) => void;
  getSessionId: () => string;
}