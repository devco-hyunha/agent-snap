// 실제 턴 되감기 확인 모달 프롭 타입 정본.

export interface RewindConfirmModalProps {
  readonly open: boolean;
  readonly initialPrompt: string;
  readonly turnIndex: number;
  readonly onCancel: () => void;
  readonly onConfirm: (prompt: string, restoreCode: boolean) => void;
}

export interface PendingRewind {
  readonly turnIndex: number;
  readonly prompt: string;
}
