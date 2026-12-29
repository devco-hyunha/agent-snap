// 큐 항목 수정·취소 UI. 큐에 쌓인 메시지를 수정하거나 취소한다.
import { Show } from "solid-js";
import { Button } from "../common/button";
import { getLocale } from "../../constants/locale";
import type { QueueActionsProps } from "../../types/queue-actions.types";

export const QueueActions = (props: QueueActionsProps) => {
  const t = getLocale();

  return (
    <Show when={props.queueCount > 0}>
      <div class="flex items-center gap-2 border-t border-line p-2">
        <span class="text-xs text-ink-muted">
          {t.QUEUE_COUNT.replace("{count}", String(props.queueCount))}
        </span>
        <Button variant="soft" onClick={props.onEdit}>
          {t.BTN_QUEUE_EDIT}
        </Button>
        <Button variant="soft" onClick={props.onCancel}>
          {t.BTN_QUEUE_CANCEL}
        </Button>
      </div>
    </Show>
  );
};