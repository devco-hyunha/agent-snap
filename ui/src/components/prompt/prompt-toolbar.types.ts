// 입력창 하단 툴바 props 정본.
import type { PromptStore } from "../../types/prompt.types";

export interface PromptToolbarProps {
  store: PromptStore;
  sessionId?: string;
  onHistoryRefresh?: () => void;
}
