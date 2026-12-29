// 도구 카드 타입.
export interface ToolCardState {
  id: string;
  name: string;
  target: string;
  status: "loading" | "completed" | "error";
  result?: string;
  diff?: string;
}

export interface ToolCardProps {
  card: ToolCardState;
}

export interface ApprovalCardState {
  id: string;
  key: string;
  kind: "command-run" | "file-write" | "file-edit" | "plan" | "question" | "secret";
  description: string;
  /** 결정 통보를 받으면 pending에서 바뀐다. 결정 상태에서는 버튼 대신 결과를 표시. */
  state: "pending" | "approved" | "denied";
  onApprove: () => void;
  onApproveSession?: () => void;
  onApprovePattern?: () => void;
  onReject: (note?: string) => void;
}

export interface ApprovalCardProps {
  card: ApprovalCardState;
}

export type ApprovalKeyAction = "reject" | "trap-next" | "trap-prev" | "none";

export interface ApprovalKindLabels {
  title: string;
  badge: string;
  badgeClass: string;
}