// 토스트 알림 store. 일회성 메시지 큐와 자동 소멸 관리.
import { createSignal } from "solid-js";

export type ToastKind = "info" | "error";

export interface Toast {
  readonly id: number;
  readonly kind: ToastKind;
  readonly message: string;
}

const INFO_DURATION = 3000;
const ERROR_DURATION = 5000;

const [toasts, setToasts] = createSignal<Toast[]>([]);
let nextId = 0;

const show = (kind: ToastKind, message: string): void => {
  const id = nextId++;
  const toast: Toast = { id, kind, message };
  setToasts((prev) => [...prev, toast]);

  const duration = kind === "error" ? ERROR_DURATION : INFO_DURATION;
  setTimeout(() => {
    setToasts((prev) => prev.filter((t) => t.id !== id));
  }, duration);
};

export const useToast = () => ({
  toasts,
  showInfo: (message: string) => show("info", message),
  showError: (message: string) => show("error", message),
});