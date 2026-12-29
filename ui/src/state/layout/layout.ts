// 레이아웃 상태 store. 열 너비·패널 열림·선택 세션을 단일 객체로 관리하고 액션을 노출한다.
import { createStore } from "solid-js";
import {
  DEFAULT_LEFT_WIDTH,
  DEFAULT_RIGHT_WIDTH,
  LEFT_MIN_WIDTH,
  RIGHT_MIN_WIDTH,
} from "../../constants/layout.constants.ts";
import {
  leftWidthFromDrag,
  rightWidthFromDrag,
  oppositeOccupancy,
  shouldAutoCollapse,
} from "./layout-resize.ts";
import { fitPanels } from "./layout-fit.ts";
import type { LayoutState, LayoutStore } from "../../types/layout.types";

/**
 * 레이아웃 상태 store를 생성한다. 열 너비·패널 열림·선택 세션을 단일 객체로 관리하고 액션을 노출한다.
 *
 * @returns 레이아웃 상태 store
 */
export const createLayoutStore = (): LayoutStore => {
  const [layout, setLayout] = createStore<LayoutState>({
    leftWidth: DEFAULT_LEFT_WIDTH,
    leftCollapsed: false,
    rightWidth: DEFAULT_RIGHT_WIDTH,
    rightCollapsed: false,
    selectedSession: null,
    rightPanelTab: "files",
  });

  const windowWidth = () => (typeof window === "undefined" ? 1200 : window.innerWidth);
  const sessionListeners = new Set<(id: string | null) => void>();

  // 열림 상태를 바꾼 뒤 창 폭에 맞춰 열 너비를 정렬한다.
  const fitCurrent = () => {
    setLayout((state) => {
      const fitted = fitPanels(
        windowWidth(),
        state.leftCollapsed,
        state.rightCollapsed,
        state.leftWidth,
        state.rightWidth,
      );
      state.leftWidth = fitted.leftWidth;
      state.rightWidth = fitted.rightWidth;
    });
  };

  return {
    get layout() {
      return layout;
    },
    toggleLeftCollapsed: () => {
      setLayout((state) => { state.leftCollapsed = !state.leftCollapsed; });
      fitCurrent();
    },
    toggleRightCollapsed: () => {
      setLayout((state) => { state.rightCollapsed = !state.rightCollapsed; });
      fitCurrent();
    },
    selectSession: (id) => {
      setLayout((state) => { state.selectedSession = id; });
      // 선택 변경을 구독자에게 알린다. 반응형 쓰기 금지 환경에서 스트림 재설정 트리거로 쓴다.
      for (const listener of sessionListeners) listener(id);
    },
    selectPanelTab: (tab) => {
      setLayout((state) => { state.rightPanelTab = tab; });
    },
    onSessionChange: (listener) => {
      sessionListeners.add(listener);
      return () => { sessionListeners.delete(listener); };
    },
    resizeLeft: (baseWidth, delta) => {
      // 시작 너비(baseWidth)에 누적 델타를 더해 계산한다. 매 move 기준이 같아 중복 적용되지 않는다.
      setLayout((state) => {
        const raw = baseWidth + delta;
        const next = leftWidthFromDrag(baseWidth, delta, windowWidth(), oppositeOccupancy(state.rightWidth, state.rightCollapsed));
        state.leftWidth = next;
        // 원시 드래그 값이 최소 크기의 40% 안쪽으로 들어가면 자동 접힘.
        if (shouldAutoCollapse(raw, LEFT_MIN_WIDTH)) state.leftCollapsed = true;
      });
    },
    resizeRight: (baseWidth, delta) => {
      setLayout((state) => {
        const raw = baseWidth - delta;
        const next = rightWidthFromDrag(baseWidth, delta, windowWidth(), oppositeOccupancy(state.leftWidth, state.leftCollapsed));
        state.rightWidth = next;
        // 원시 드래그 값이 최소 크기의 40% 안쪽으로 들어가면 자동 접힘.
        if (shouldAutoCollapse(raw, RIGHT_MIN_WIDTH)) state.rightCollapsed = true;
      });
    },
    fitToWindow: () => {
      fitCurrent();
    },
  };
};