// 도구 카드 타입.
export interface ToolCardState {
  id: string;
  name: string;
  target: string;
  status: "loading" | "completed" | "error";
  result?: string;
}

export interface ToolCardProps {
  card: ToolCardState;
}

export interface ApprovalCardState {
  id: string;
  key: string;
  kind: "command-run" | "file-write" | "file-edit";
  description: string;
  onApprove: () => void;
  onReject: () => void;
}

export interface ApprovalCardProps {
  card: ApprovalCardState;
}