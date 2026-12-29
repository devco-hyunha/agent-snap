// 도구 카드 UI. 이름·대상·상태 전이·인라인 Diff 미리보기·결과 복사를 표시한다.
import { For, Show, createSignal } from "solid-js";
import { Button } from "../common/button";
import { getLocale } from "../../constants/locale";
import { useToast } from "../../state/toast/toast.ts";
import type { ToolCardProps } from "../../types/tool-card.types";

const diffLineClass = (line: string): string => {
  if (line.startsWith("+") && !line.startsWith("+++")) return "bg-success/10 text-success";
  if (line.startsWith("-") && !line.startsWith("---")) return "bg-danger/10 text-danger";
  return "text-ink-muted";
};

export const ToolCard = (props: ToolCardProps) => {
  const t = getLocale();
  const toast = useToast();
  const [showDiff, setShowDiff] = createSignal(false);

  const statusColor = () => {
    if (props.card.status === "loading") return "text-ink-muted";
    if (props.card.status === "completed") return "text-success";
    return "text-danger";
  };

  const diffLines = () => (props.card.diff ? props.card.diff.split("\n") : []);

  return (
    <div class="rounded-[var(--radius-card)] border border-line bg-surface-raised p-2">
      <div class="flex items-center justify-between gap-2">
        <span class="text-sm font-medium text-ink">{props.card.name}</span>
        <span class={`text-xs ${statusColor()}`}>
          {props.card.status === "loading" ? "..." : props.card.status}
        </span>
      </div>
      <Show when={props.card.target}>
        <p class="mt-1 text-xs text-ink-muted">{props.card.target}</p>
      </Show>
      <Show when={props.card.result}>
        <p class="mt-1 whitespace-pre-wrap break-words text-xs text-ink">{props.card.result}</p>
      </Show>
      <div class="mt-1.5 flex items-center gap-2">
        <Show when={props.card.diff}>
          <Button
            variant="chip"
            class="text-ink-soft"
            onClick={() => setShowDiff((prev) => !prev)}
          >
            {showDiff() ? t.TOOL_INLINE_DIFF_HIDE : t.TOOL_INLINE_DIFF_SHOW}
          </Button>
        </Show>
        <Show when={props.card.result}>
          <Button
            variant="chip"
            class="text-ink"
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
      <Show when={showDiff() && diffLines().length > 0}>
        <pre class="mt-2 max-h-60 overflow-auto rounded-[var(--radius-control)] border border-line bg-surface-code p-2 font-mono text-[11px]">
          <For each={diffLines()}>
            {(line) => <div class={diffLineClass(line)}>{line}</div>}
          </For>
        </pre>
      </Show>
    </div>
  );
};
