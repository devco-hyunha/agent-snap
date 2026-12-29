// 큐 항목 액션 props 정본.
export interface QueueActionsProps {
  queueCount: number;
  queuedMessages: readonly string[];
  onEditAt: (index: number, nextText: string) => void;
  onCancelAt: (index: number) => void;
  onFlush?: () => void;
}
