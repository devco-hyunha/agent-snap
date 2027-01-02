// 프롬프트 입력 히스토리 탐색 상태 타입 정본.

export interface PromptHistoryState {
  readonly items: readonly string[];
  readonly cursor: number;
  readonly draft: string;
}
