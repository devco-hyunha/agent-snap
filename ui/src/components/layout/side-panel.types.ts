// 우측 패널 props(접기 버튼 props·활성 탭·전환 액션·컨텍스트 첨부 콜백)
import type { SidePanelTab } from "../../types/layout.types";
import type { CollapseButtonProps } from "../common/button.types";

export interface SidePanelProps extends CollapseButtonProps {
  activeTab: SidePanelTab;
  onSelectTab: (tab: SidePanelTab) => void;
  getSessionId: () => string;
  onSendToChat?: (text: string) => void;
  onAttachTerminal?: (snapshot: string) => void;
}
