// 대화 하단 컨텍스트 토큰 사용량 게이지 및 원클릭 압축 바.
import { Show, createMemo } from "solid-js";
import { getLocale } from "../../constants/locale";
import { computeContextUsage } from "../../state/chat/context-gauge.ts";
import { Button } from "../common/button";
import type { ContextGaugeProps } from "./context-gauge.types";

export const ContextGauge = (props: ContextGaugeProps) => {
  const t = getLocale();
  const usage = createMemo(() =>
    computeContextUsage(props.rows, props.contextWindow, props.promptTokens),
  );
  const barColor = () => {
    const level = usage().level;
    if (level === "critical") return "bg-danger";
    if (level === "warn") return "bg-warning";
    return "bg-accent";
  };

  return (
    <footer class="sticky bottom-0 flex items-center justify-between gap-2 border-t border-line bg-surface px-2 py-1 text-[11px] text-ink-muted">
      <div class="flex min-w-0 flex-1 items-center gap-2">
        <span class="shrink-0">{t.CONTEXT_USAGE_LABEL}</span>
        <div class="h-1.5 w-24 shrink-0 overflow-hidden rounded-full bg-surface-raised">
          <div class={`h-full transition-all ${barColor()}`} style={{ width: `${usage().percent}%` }} />
        </div>
        <span class="truncate font-mono">
          ~{usage().tokens.toLocaleString()} / {usage().window.toLocaleString()} ({usage().percent}%)
        </span>
      </div>
      <Show when={usage().tokens > 0 && !props.isRunning}>
        <Button variant="chip" onClick={props.onCompact}>
          {t.CONTEXT_COMPACT_BTN}
        </Button>
      </Show>
    </footer>
  );
};
