// Thinking(추론) 접이식 블록 컴포넌트. 기본 접힘 상태에서 클릭으로 펼침/접기.
import { Show, createSignal } from "solid-js";
import { Button } from "../common/button";
import { getLocale } from "../../constants/locale";
import type { ThinkingBlockProps } from "./thinking-block.types.ts";

export const ThinkingBlock = (props: ThinkingBlockProps) => {
  const t = getLocale();
  const [expanded, setExpanded] = createSignal(false);

  return (
    <div class="rounded-[var(--radius-card)] border border-line bg-surface-raised px-3 py-2 text-xs">
      <div class="flex items-center justify-between gap-2">
        <span class="font-medium text-ink-soft">{t.THINKING_TITLE}</span>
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