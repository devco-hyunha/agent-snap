// 코드 블록 뷰. 언어 라벨·복사·파일 적용·터미널 실행·긴 블록 접기/펼치기.
import { Show, createSignal } from "solid-js";
import { Button } from "../common/button";
import { getLocale } from "../../constants/locale";
import { authHeaders, resolveRequestUrl } from "../../services/auth.ts";
import { useToast } from "../../state/toast/toast.ts";
import type { CodeBlockViewProps } from "./code-block-view.types.ts";

const COLLAPSE_THRESHOLD_LINES = 18;
const SHELL_LANGS = new Set(["sh", "bash", "zsh", "shell", "powershell", "ps1", "cmd", "pwsh"]);

export const CodeBlockView = (props: CodeBlockViewProps) => {
  const t = getLocale();
  const toast = useToast();
  const collapsible = () => props.block.lineCount > COLLAPSE_THRESHOLD_LINES;
  const [collapsed, setCollapsed] = createSignal(false);
  const isShell = () => SHELL_LANGS.has((props.block.lang || "").toLowerCase());

  const handleCopy = () => {
    void navigator.clipboard
      .writeText(props.block.code)
      .then(() => toast.showInfo(t.COPIED_TOAST))
      .catch(() => toast.showError(t.COPY_FAILED));
  };

  const handleApplyFile = async () => {
    const targetPath = window.prompt(t.CODE_APPLY_PROMPT);
    if (!targetPath || targetPath.trim().length === 0) return;
    try {
      const url = await resolveRequestUrl("/files/write");
      const res = await fetch(url, {
        method: "POST",
        headers: { "Content-Type": "application/json", ...(await authHeaders()) },
        body: JSON.stringify({ path: targetPath.trim(), content: props.block.code }),
      });
      if (!res.ok) throw new Error(`${res.status}`);
      toast.showInfo(t.CODE_APPLIED);
    } catch {
      toast.showError(t.CODE_APPLY_FAILED);
    }
  };

  const handleRunTerminal = () => {
    window.dispatchEvent(
      new CustomEvent("snap:terminal-run", { detail: { command: props.block.code } }),
    );
    toast.showInfo(t.CODE_SENT_TERMINAL);
  };

  return (
    <div class="overflow-hidden rounded-[var(--radius-card)] border border-line bg-surface-code">
      <div class="flex items-center justify-between border-b border-line bg-surface-raised px-3 py-1 text-xs text-ink-muted">
        <span class="font-mono">
          {props.block.lang || "text"} · {t.CODE_LINES.replace("{count}", String(props.block.lineCount))}
        </span>
        <div class="flex items-center gap-1.5">
          <Show when={collapsible()}>
            <Button variant="chip" onClick={() => setCollapsed((prev) => !prev)}>
              {collapsed() ? t.CODE_EXPAND : t.CODE_COLLAPSE}
            </Button>
          </Show>
          <Show when={isShell()}>
            <Button variant="chip" onClick={handleRunTerminal}>
              {t.CODE_RUN_TERMINAL}
            </Button>
          </Show>
          <Button variant="chip" onClick={() => void handleApplyFile()}>
            {t.CODE_APPLY_FILE}
          </Button>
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
