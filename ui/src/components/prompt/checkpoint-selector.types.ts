// 체크포인트 타임라인 셀렉터 props
import type { PromptStore } from "../../types/prompt.types";

export interface CheckpointSelectorProps {
  readonly sessionId?: string;
  readonly store: PromptStore;
  readonly onHistoryRefresh?: () => void;
}
