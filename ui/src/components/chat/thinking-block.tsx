// Thinking(추론) 접이식 블록 컴포넌트. 스트리밍 진행·경과 시간·완료 후 자동 접기.
import { Show, createEffect, createSignal, onCleanup } from "solid-js";
import { Button } from "../common/button";
import { getLocale } from "../../constants/locale";
import type { ThinkingBlockProps } from "./thinking-block.types.ts";

export const ThinkingBlock = (props: ThinkingBlockProps) => {
  const t = getLocale();
  const [expanded, setExpanded] = createSignal(false);
  const [elapsedMs, setElapsedMs] = createSignal(0);
  const [streaming, setStreaming] = createSignal(true);

  createEffect(
    () => props.text,
    () => {
      setStreaming(true);
      const started = Date.now();
      const tick = window.setInterval(() => {
        setElapsedMs((prev) => prev + 200);
      }, 200);
      const settle = window.setTimeout(() => {
        setStreaming(false);
        setExpanded(false);
        window.clearInterval(tick);
        setElapsedMs((prev) => Math.max(prev, Date.now() - started));
      }, 1500);
      onCleanup(() => {
        window.clearInterval(tick);
        window.clearTimeout(settle);
      });
    },
  );

  const elapsedLabel = () => `${(elapsedMs() / 1000).toFixed(1)}s`;

  return (
    <div class="rounded-[var(--radius-card)] border border-line bg-surface-raised px-3 py-2 text-xs">
      <div class="flex items-center justify-between gap-2">
        <span class="flex items-center gap-1.5 font-medium text-ink-soft">
          <Show when={streaming()}>
            <span class="inline-block h-1.5 w-1.5 animate-pulse rounded-full bg-accent" />
          </Show>
          {streaming() ? t.THINKING_STREAMING : t.THINKING_TITLE}
          <Show when={elapsedMs() > 0}>
            <span class="font-mono text-[10px] text-ink-muted">({elapsedLabel()})</span>
          </Show>
        </span>
        <Button
          variant="chip"
          class="text-ink-muted"
          ariaExpanded={expanded() ? "true" : "false"}
          onClick={() => setExpanded((prev) => !prev)}
        >
          {expanded() ? t.THINKING_HIDE : t.THINKING_SHOW}
        </Button>
      </div>
      <Show when={expanded()}>
        <pre class="mt-2 whitespace-pre-wrap break-words font-mono text-xs text-ink-muted">
          {props.text}
        </pre>
      </Show>
    </div>
  );
};
