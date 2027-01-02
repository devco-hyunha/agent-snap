// 우측 패널 탭 식별자 유니온(표시 순서: files → changes → terminal → browser → chat)
export type SidePanelTab = "files" | "changes" | "terminal" | "browser" | "chat";

// 레이아웃 상태 단일 객체의 모양. 열 너비·패널 열림·선택 세션·패널 탭을 한자리에 모은다.
export interface LayoutState {
  leftWidth: number;
  leftCollapsed: boolean;
  rightWidth: number;
  rightCollapsed: boolean;
  selectedSession: string | null;
  rightPanelTab: SidePanelTab;
}

// 레이아웃 상태 store가 노출하는 면. 액션과 읽기 전용 상태를 함께 담음.
export interface LayoutStore {
  readonly layout: LayoutState;
  toggleLeftCollapsed: () => void;
  toggleRightCollapsed: () => void;
  selectSession: (id: string | null) => void;
  selectPanelTab: (tab: SidePanelTab) => void;
  onSessionChange: (listener: (id: string | null) => void) => () => void;
  resizeLeft: (baseWidth: number, delta: number) => void;
  resizeRight: (baseWidth: number, delta: number) => void;
  fitToWindow: () => void;
}