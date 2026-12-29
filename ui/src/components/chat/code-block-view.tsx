// 코드 블록 뷰. 언어 라벨·복사·긴 블록 접기/펼치기를 담당한다.
import { Show, createSignal } from "solid-js";
import { Button } from "../common/button";
import { getLocale } from "../../constants/locale";
import { useToast } from "../../state/toast/toast.ts";
import type { CodeBlockViewProps } from "./code-block-view.types.ts";

// 접기 기준 라인 수. 이보다 긴 코드블록만 접기 버튼을 보여준다.
const COLLAPSE_THRESHOLD_LINES = 18;

export const CodeBlockView = (props: CodeBlockViewProps) => {
  const t = getLocale();
  const toast = useToast();
  const collapsible = () => props.block.lineCount > COLLAPSE_THRESHOLD_LINES;
  const [collapsed, setCollapsed] = createSignal(false);

  const handleCopy = () => {
    void navigator.clipboard
      .writeText(props.block.code)
      .then(() => toast.showInfo(t.COPIED_TOAST))
      .catch(() => toast.showError(t.COPY_FAILED));
  };

  return (
    <div class="overflow-hidden rounded-[var(--radius-card)] border border-line bg-surface-code">
      <div class="flex items-center justify-between border-b border-line bg-surface-raised px-3 py-1 text-xs text-ink-muted">
        <span class="font-mono">
          {props.block.lang || "text"} · {t.CODE_LINES.replace("{count}", String(props.block.lineCount))}
        </span>
        <div class="flex items-center gap-2">
          <Show when={collapsible()}>
            <Button variant="chip" onClick={() => setCollapsed((prev) => !prev)}>
              {collapsed() ? t.CODE_EXPAND : t.CODE_COLLAPSE}
            </Button>
          </Show>
          <Button variant="chip" class="text-ink" onClick={handleCopy}>
            {t.BTN_COPY}
          </Button>
        </div>
      </div>
      <Show when={!collapsed()}>
        <pre class="overflow-x-auto p-3 font-mono text-xs leading-relaxed text-ink">
          {/* highlight.js 이스케이프/토큰 출력만 삽입 */}
          {/* eslint-disable-next-line solid/no-innerhtml */}
          <code innerHTML={props.block.highlightedHtml} />
        </pre>
      </Show>
    </div>
  );
};