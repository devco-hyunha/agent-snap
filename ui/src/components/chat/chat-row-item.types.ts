// 대화 행 아이템이 받는 props.
import type { ChatRowView } from "../../state/chat/types.ts";

export interface ChatRowItemProps {
  readonly view: ChatRowView;
  readonly matched: boolean;
  readonly activeMatch: boolean;
  readonly onCopy?: (text: string) => void;
  readonly onEditResend?: (text: string) => void;
  readonly onRegenerate?: () => void;
  readonly onForkHere?: (turnIndex: number) => void;
}
