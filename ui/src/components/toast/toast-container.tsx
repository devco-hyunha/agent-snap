// 토스트 표시 뷰.
import { For } from "@solidjs/web";
import { useToast } from "../../state/toast/toast";

export const ToastContainer = () => {
  const { toasts } = useToast();

  return (
    <div class="fixed bottom-4 right-4 flex flex-col gap-2 z-50" aria-live="polite">
      <For each={toasts()}>
        {(toast) => (
          <div
            class={`rounded px-4 py-2 text-sm shadow-lg ${
              toast.kind === "error"
                ? "bg-red-600 text-white"
                : "bg-ink-soft text-surface"
            }`}
          >
            {toast.message}
          </div>
        )}
      </For>
    </div>
  );
};