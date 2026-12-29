// 토스트 알림 store. 일회성 메시지 큐와 자동 소멸 관리.
import { createSignal } from "solid-js";
import { ERROR_DURATION, INFO_DURATION } from "../../constants/toast.constants.ts";
import type { Toast, ToastAction, ToastKind, ToastStore } from "./types.ts";

/** 토스트 store를 생성함. 큐와 소멸 타이머는 생성한 인스턴스 안에서만 공유됨. */
export const createToastStore = (): ToastStore => {
  const [toasts, setToasts] = createSignal<Toast[]>([]);
  let nextId = 0;

  const dismiss = (id: number): void => {
    setToasts((prev) => prev.filter((t) => t.id !== id));
  };

  const show = (kind: ToastKind, message: string, action?: ToastAction): void => {
    const id = nextId++;
    const toast: Toast = { id, kind, message, action };
    setToasts((prev) => [...prev, toast]);

    const duration = kind === "error" ? ERROR_DURATION : INFO_DURATION;
    setTimeout(() => dismiss(id), duration);
  };

  return {
    toasts,
    showInfo: (message: string, action?: ToastAction) => show("info", message, action),
    showError: (message: string) => show("error", message),
    dismiss,
  };
};

/** 앱 전체가 공유하는 토스트 단일 인스턴스. */
const toastStore = createToastStore();

/** 컴포넌트에서 공유 토스트 store에 접근함. */
export const useToast = (): ToastStore => toastStore;