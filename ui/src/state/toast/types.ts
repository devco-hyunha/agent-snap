// 토스트 슬라이스 타입 정본.
export type ToastKind = "info" | "error";

export interface ToastAction {
  readonly label: string;
  readonly onClick: () => void;
}

export interface Toast {
  readonly id: number;
  readonly kind: ToastKind;
  readonly message: string;
  readonly action?: ToastAction;
}

export interface ToastStore {
  readonly toasts: () => Toast[];
  showInfo: (message: string, action?: ToastAction) => void;
  showError: (message: string) => void;
  dismiss: (id: number) => void;
}