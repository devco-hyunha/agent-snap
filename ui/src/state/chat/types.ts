// 대화 행 표시 재료 타입 정본.
import type { ApprovalCardState, ToolCardState } from "../../types/tool-card.types";

export interface ChatRowView {
  after: number;
  text: string;
  isMarkdown?: boolean;
  turnIndex?: number;
  timestamp?: number;
  reasoning?: string;
  monitor?: { category: string; rule: string; text: string };
  userMessage?: {
    text: string;
    attachmentCount: number;
    pending: boolean;
    failed: boolean;
    turnIndex?: number;
    timestamp?: number;
    images?: readonly { name: string; mediaType: string; data: string }[];
  };
  toolCall?: ToolCardState;
  toolResult?: ToolCardState;
  approval?: ApprovalCardState;
  image?: { id: string; name: string; mediaType: string; data: string; overLimit: boolean };
}