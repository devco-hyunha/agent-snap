// 사용자 말풍선 props 정본.
import type { ChatRowView } from "../../state/chat/types.ts";

export interface UserMessageBubbleProps {
  readonly message: NonNullable<ChatRowView["userMessage"]>;
  readonly onCopy?: (text: string) => void;
  readonly onEditResend?: (text: string) => void;
  readonly onForkHere?: (turnIndex: number) => void;
}
