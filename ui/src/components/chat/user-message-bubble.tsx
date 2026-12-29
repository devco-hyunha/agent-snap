// 사용자 메시지 말풍선. 본문·시각·상태·첨부 이미지·복사/편집 재전송/분기 버튼을 렌더.
import { For, Show } from "solid-js";
import { getLocale } from "../../constants/locale";
import { formatTimestamp } from "../../state/chat/format-time.ts";
import { Button } from "../common/button";
import type { UserMessageBubbleProps } from "./user-message-bubble.types.ts";

export const UserMessageBubble = (props: UserMessageBubbleProps) => {
  const t = getLocale();
  const timeText = () => formatTimestamp(props.message.timestamp);
  return (
    <div class="ml-auto max-w-[85%] rounded-[var(--radius-card)] border border-line-strong bg-surface-user px-3 py-2">
      <div class="mb-1 flex items-center justify-between gap-2 text-[11px] text-ink-soft">
        <span class="font-medium">{t.USER_LABEL}</span>
        <div class="flex items-center gap-2">
          <Show when={timeText().length > 0}>
            <span class="text-ink-muted">{timeText()}</span>
          </Show>
          <Show when={props.message.pending}>
            <span class="text-ink-muted">{t.USER_SENDING}</span>
          </Show>
          <Show when={props.message.failed}>
            <span class="text-danger">{t.USER_FAILED}</span>
          </Show>
        </div>
      </div>
      <p class="whitespace-pre-wrap break-words text-sm text-ink">{props.message.text}</p>
      <Show when={(props.message.images?.length ?? 0) > 0}>
        <div class="mt-2 flex flex-wrap gap-2">
          <For each={props.message.images}>
            {(img) => (
              <img
                src={`data:${img.mediaType};base64,${img.data}`}
                alt={img.name}
                class="max-h-36 max-w-[200px] rounded border border-line object-contain"
              />
            )}
          </For>
        </div>
      </Show>
      <Show when={props.message.attachmentCount > 0 && (props.message.images?.length ?? 0) === 0}>
        <p class="mt-1 text-xs text-ink-muted">
          {t.USER_ATTACHMENTS.replace("{count}", String(props.message.attachmentCount))}
        </p>
      </Show>
      <div class="mt-1.5 flex justify-end gap-1 opacity-75 hover:opacity-100">
        <Show when={props.onCopy}>
          <Button variant="quiet" onClick={() => props.onCopy?.(props.message.text)}>
            {t.MSG_COPY}
          </Button>
        </Show>
        <Show when={props.onEditResend}>
          <Button variant="quiet" onClick={() => props.onEditResend?.(props.message.text)}>
            {t.MSG_EDIT_RESEND}
          </Button>
        </Show>
        <Show when={props.onForkHere && props.message.turnIndex}>
          {(turnIdx) => (
            <Button variant="quiet" onClick={() => props.onForkHere?.(turnIdx())}>
              {t.MSG_FORK_HERE}
            </Button>
          )}
        </Show>
      </div>
    </div>
  );
};
