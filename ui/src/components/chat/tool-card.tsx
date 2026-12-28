// 도구 카드 UI. 이름·대상·결과 한 줄을 표시하고 결과를 복사하면 토스트가 뜬다.
import { Show } from "solid-js";
import { Button } from "@kobalte/core/button";
import { getLocale } from "../../constants/locale";
import { useToast } from "../../state/toast/toast.ts";
import type { ToolCardProps } from "../../types/tool-card.types";

export const ToolCard = (props: ToolCardProps) => {
  const t = getLocale();
  const toast = useToast();

  const statusColor = () => {
    if (props.card.status === "loading") return "text-ink-muted";
    if (props.card.status === "completed") return "text-ink";
    return "text-red-600";
  };

  return (
    <div class="rounded border border-line p-2">
      <div class="flex items-center justify-between">
        <span class="text-sm font-medium text-ink">{props.card.name}</span>
        <span class={`text-xs ${statusColor()}`}>
          {props.card.status === "loading" ? "..." : props.card.status}
        </span>
      </div>
      <Show when={props.card.target}>
        <p class="mt-1 text-xs text-ink-muted">{props.card.target}</p>
      </Show>
      <Show when={props.card.result}>
        <p class="mt-1 text-xs text-ink">{props.card.result}</p>
        <Button
          class="mt-1 rounded border border-line px-2 py-0.5 text-xs text-ink"
          onClick={() => {
            void navigator.clipboard
              .writeText(props.card.result!)
              .then(() => toast.showInfo(t.COPIED_TOAST))
              .catch(() => toast.showError(t.COPY_FAILED));
          }}
        >
          {t.BTN_COPY}
        </Button>
      </Show>
    </div>
  );
};