// 도구 카드 UI. 이름·구조화 대상·파일 이동·12줄 초과 결과 접기·인라인 Diff·복사.
import { For, Show, createMemo, createSignal } from "solid-js";
import { Button } from "../common/button";
import { getLocale } from "../../constants/locale";
import { requestOpenFile } from "../../state/files/quick-open.ts";
import { useToast } from "../../state/toast/toast.ts";
import type { ToolCardProps } from "../../types/tool-card.types";

const RESULT_COLLAPSE_LINES = 12;

const diffLineClass = (line: string): string => {
  if (line.startsWith("+") && !line.startsWith("+++")) return "bg-success/10 text-success";
  if (line.startsWith("-") && !line.startsWith("---")) return "bg-danger/10 text-danger";
  return "text-ink-muted";
};

const parseTargetPairs = (target?: string): readonly [string, string][] | null => {
  if (!target || !target.trim().startsWith("{")) return null;
  try {
    const parsed = JSON.parse(target) as Record<string, unknown>;
    if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) return null;
    return Object.entries(parsed).map(([k, v]) => [k, typeof v === "string" ? v : JSON.stringify(v)]);
  } catch {
    return null;
  }
};

const looksLikePath = (value: string): boolean =>
  value.length > 0 &&
  !value.includes("\n") &&
  (value.includes("/") || value.includes("\\") || /\.[a-z0-9]{1,6}$/i.test(value));

export const ToolCard = (props: ToolCardProps) => {
  const t = getLocale();
  const toast = useToast();
  const [showDiff, setShowDiff] = createSignal(false);
  const [resultExpanded, setResultExpanded] = createSignal(false);

  const statusColor = () => {
    if (props.card.status === "loading") return "text-ink-muted";
    if (props.card.status === "completed") return "text-success";
    return "text-danger";
  };

  const targetPairs = createMemo(() => parseTargetPairs(props.card.target));
  const resultLines = createMemo(() => (props.card.result ? props.card.result.split("\n") : []));
  const isLongResult = () => resultLines().length > RESULT_COLLAPSE_LINES;
  const visibleResult = () => {
    const lines = resultLines();
    if (!isLongResult() || resultExpanded()) return props.card.result ?? "";
    return `${lines.slice(0, RESULT_COLLAPSE_LINES).join("\n")}\n...`;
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
      <Show when={targetPairs()} fallback={
        <Show when={props.card.target}>
          {(target) => (
            <Show when={looksLikePath(target())} fallback={<p class="mt-1 text-xs text-ink-muted">{target()}</p>}>
              <button
                type="button"
                class="mt-1 font-mono text-xs text-accent underline-offset-2 hover:underline"
                onClick={() => requestOpenFile(target())}
              >
                {target()}
              </button>
            </Show>
          )}
        </Show>
      }>
        {(pairs) => (
          <dl class="mt-1 grid grid-cols-[auto_1fr] gap-x-2 gap-y-0.5 font-mono text-[11px]">
            <For each={pairs()}>
              {([k, v]) => (
                <>
                  <dt class="text-ink-muted">{k}:</dt>
                  <dd class="truncate text-ink">
                    <Show when={k === "path" && looksLikePath(v)} fallback={v}>
                      <button
                        type="button"
                        class="text-accent hover:underline"
                        onClick={() => requestOpenFile(v)}
                      >
                        {v}
                      </button>
                    </Show>
                  </dd>
                </>
              )}
            </For>
          </dl>
        )}
      </Show>
      <Show when={props.card.result}>
        <p class="mt-1 whitespace-pre-wrap break-words font-mono text-xs text-ink">{visibleResult()}</p>
      </Show>
      <div class="mt-1.5 flex items-center gap-2">
        <Show when={isLongResult()}>
          <Button variant="chip" onClick={() => setResultExpanded((prev) => !prev)}>
            {resultExpanded() ? t.TOOL_RESULT_COLLAPSE : t.TOOL_RESULT_EXPAND}
          </Button>
        </Show>
        <Show when={props.card.diff}>
          <Button variant="chip" class="text-ink-soft" onClick={() => setShowDiff((prev) => !prev)}>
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
