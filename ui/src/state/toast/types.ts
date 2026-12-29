// 토스트 슬라이스 타입 정본.
export type ToastKind = "info" | "error";

export interface Toast {
  readonly id: number;
  readonly kind: ToastKind;
  readonly message: string;
}

export interface ToastStore {
  readonly toasts: () => Toast[];
  showInfo: (message: string) => void;
  showError: (message: string) => void;
}