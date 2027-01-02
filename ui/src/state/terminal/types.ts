// 터미널 다중 탭 상태 타입 정본.

export interface TerminalTabsState {
  readonly tabs: readonly number[];
  readonly activeId: number;
  readonly nextId: number;
}
