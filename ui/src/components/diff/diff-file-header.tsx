// diff 파일 카드 헤더. 아코디언 토글·스테이지/언스테이지·인라인 되돌리기 확인을 맡음.
import { Show } from "@solidjs/web";
import { createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { Button } from "../common/button";
import type { DiffFileHeaderProps } from "./diff-file-header.types.ts";

export const DiffFileHeader = (props: DiffFileHeaderProps) => {
  const t = getLocale();
  const [confirmRevert, setConfirmRevert] = createSignal(false);

  return (
    <div class="flex items-center gap-1 px-2 py-1 hover:bg-line">
      <button
        type="button"
        class="flex min-w-0 flex-1 items-center justify-between gap-2 text-left text-xs text-ink"
        aria-expanded={props.collapsed ? "false" : "true"}
        onClick={props.onToggle}
      >
        <span class="min-w-0 truncate">{props.path}</span>
        <span class="shrink-0 text-ink-muted">
          {t.DIFF_FILE_LINES.replace("{count}", String(props.totalLines))}
        </span>
      </button>
      <Show when={props.onStage}>
        <Button variant="quiet" onClick={() => void props.onStage?.()}>
          {t.DIFF_STAGE_BTN}
        </Button>
      </Show>
      <Show when={props.onUnstage}>
        <Button variant="quiet" onClick={() => void props.onUnstage?.()}>
          {t.DIFF_UNSTAGE_BTN}
        </Button>
      </Show>
      <Show
        when={confirmRevert()}
        fallback={
          <Button variant="quiet" onClick={() => setConfirmRevert(true)}>
            {t.DIFF_REVERT_BTN}
          </Button>
        }
      >
        <Button
          variant="outline"
          class="border-danger text-danger"
          onClick={() => {
            setConfirmRevert(false);
            void props.onRevert();
          }}
        >
          {t.DIFF_REVERT_CONFIRM}
        </Button>
        <Button variant="quiet" onClick={() => setConfirmRevert(false)}>
          {t.BTN_CLOSE}
        </Button>
      </Show>
    </div>
  );
};
