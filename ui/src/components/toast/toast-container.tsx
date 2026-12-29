// 토스트 표시 뷰(선택 액션 버튼 포함)
import { For, Show } from "@solidjs/web";
import { useToast } from "../../state/toast/toast";

export const ToastContainer = () => {
  const { toasts, dismiss } = useToast();

  return (
    <div class="fixed bottom-4 right-4 z-50 flex flex-col gap-2" aria-live="polite">
      <For each={toasts()}>
        {(toast) => (
          <div
            class={`flex items-center gap-2 rounded px-4 py-2 text-sm shadow-lg ${
              toast.kind === "error"
                ? "bg-danger text-ink"
                : "bg-ink-soft text-surface"
            }`}
          >
            <span>{toast.message}</span>
            <Show when={toast.action}>
              {(act) => (
                <button
                  type="button"
                  class="rounded border border-surface/40 px-2 py-0.5 text-xs font-medium underline-offset-2 hover:underline"
                  onClick={() => {
                    act().onClick();
                    dismiss(toast.id);
                  }}
                >
                  {act().label}
                </button>
              )}
            </Show>
          </div>
        )}
      </For>
    </div>
  );
};