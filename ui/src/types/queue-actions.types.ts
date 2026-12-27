// 큐 항목 수정·취소 props 정본.
export interface QueueActionsProps {
  queueCount: number;
  onEdit: () => void;
  onCancel: () => void;
}