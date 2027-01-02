// 터미널 다중 탭 순수 상태 전이(추가·선택·닫기·최대 개수 제한).
import type { TerminalTabsState } from "./types.ts";

export const MAX_TERMINAL_TABS = 6;

export const createInitialTerminalTabs = (): TerminalTabsState => ({
  tabs: [1],
  activeId: 1,
  nextId: 2,
});

export const addTerminalTab = (state: TerminalTabsState): TerminalTabsState => {
  if (state.tabs.length >= MAX_TERMINAL_TABS) return state;
  const id = state.nextId;
  return {
    tabs: [...state.tabs, id],
    activeId: id,
    nextId: id + 1,
  };
};

export const selectTerminalTab = (
  state: TerminalTabsState,
  id: number,
): TerminalTabsState => {
  if (!state.tabs.includes(id)) return state;
  return { ...state, activeId: id };
};

export const closeTerminalTab = (
  state: TerminalTabsState,
  id: number,
): TerminalTabsState => {
  if (state.tabs.length <= 1 || !state.tabs.includes(id)) return state;
  const remaining = state.tabs.filter((item) => item !== id);
  const nextActive =
    state.activeId === id ? (remaining[remaining.length - 1] ?? 1) : state.activeId;
  return {
    tabs: remaining,
    activeId: nextActive,
    nextId: state.nextId,
  };
};
