// 프롬프트 입력 히스토리(↑/↓) 순수 상태 전이 로직.
import { PROMPT_HISTORY_MAX } from "../../constants/prompt.constants.ts";
import type { PromptHistoryState } from "./history.types.ts";

export const createInitialHistory = (): PromptHistoryState => ({
  items: [],
  cursor: -1,
  draft: "",
});

/** 전송한 프롬프트를 히스토리 끝에 추가하고 최대 개수 유지. */
export const pushHistoryEntry = (
  state: PromptHistoryState,
  text: string,
): PromptHistoryState => {
  const trimmed = text.trim();
  if (trimmed.length === 0) return { ...state, cursor: -1, draft: "" };
  const last = state.items[state.items.length - 1];
  const nextItems =
    last === trimmed
      ? [...state.items]
      : [...state.items, trimmed].slice(-PROMPT_HISTORY_MAX);
  return { items: nextItems, cursor: -1, draft: "" };
};

/** `up`/`down` 키 탐색으로 다음 입력 텍스트와 히스토리 상태 반환. */
export const navigateHistory = (
  state: PromptHistoryState,
  direction: "up" | "down",
  currentText: string,
): { readonly state: PromptHistoryState; readonly text: string } | null => {
  if (state.items.length === 0) return null;
  if (direction === "up") {
    if (state.cursor === -1) {
      const nextCursor = state.items.length - 1;
      return {
        state: { items: state.items, cursor: nextCursor, draft: currentText },
        text: state.items[nextCursor] ?? currentText,
      };
    }
    if (state.cursor <= 0) return null;
    const nextCursor = state.cursor - 1;
    return {
      state: { ...state, cursor: nextCursor },
      text: state.items[nextCursor] ?? currentText,
    };
  }
  if (state.cursor === -1) return null;
  if (state.cursor >= state.items.length - 1) {
    return {
      state: { items: state.items, cursor: -1, draft: "" },
      text: state.draft,
    };
  }
  const nextCursor = state.cursor + 1;
  return {
    state: { ...state, cursor: nextCursor },
    text: state.items[nextCursor] ?? state.draft,
  };
};
