// 대화 뷰가 받는 props.
import type { StreamStoreInternals } from "../state/chat/stream/types.ts";
import type { ChatSearchStore } from "./chat-search.types";
import type { PromptStore } from "./prompt.types";

export interface ChatViewProps {
  store: StreamStoreInternals;
  promptStore: PromptStore;
  searchStore?: ChatSearchStore;
  sessionId?: string;
  onSelectSession?: (id: string) => void;
  onHistoryRefresh?: () => void;
  onReconnectStream?: () => void;
  promptTokens?: number;
  contextWindow?: number;
}