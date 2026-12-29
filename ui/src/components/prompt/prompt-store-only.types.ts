// 입력창 컨텍스트 피커 및 첨부 바 공통 store props
import type { PromptStore } from "../../types/prompt.types";

export interface PromptStoreOnlyProps {
  readonly store: PromptStore;
}
