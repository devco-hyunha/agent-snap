// 대화 행 한 개를 렌더. 사용자 말풍선·카드·이미지·텍스트 분기는 표시 재료 기준.
import { Show } from "solid-js";
import { getLocale } from "../../constants/locale";
import { ApprovalCard } from "./approval-card";
import { ImageAttachment } from "./image-attachment";
import { MarkdownContent } from "./markdown-content";
import { MonitorBadge } from "./monitor-badge";
import { RowText } from "./row-text";
import { ThinkingBlock } from "./thinking-block";
import { ToolCard } from "./tool-card";
import type { ChatRowItemProps } from "./chat-row-item.types.ts";

export const ChatRowItem = (props: ChatRowItemProps) => {
  const t = getLocale();
  const hasCard = () =>
    Boolean(
      props.view.userMessage ||
        props.view.reasoning ||
        props.view.monitor ||
        props.view.approval ||
        props.view.toolCall ||
        props.view.toolResult ||
        props.view.image,
    );
  const highlightClass = () => {
    if (props.activeMatch) return "bg-warning/20 ring-1 ring-warning/70";
    if (props.matched) return "bg-warning/10";
    return "";
  };
  return (
    <div
      data-row-after={props.view.after}
      class={`border-b border-line py-2 text-sm text-ink ${highlightClass()}`}
    >
      <Show when={props.view.userMessage}>
        {(msg) => (
          <div class="ml-auto max-w-[85%] rounded-[var(--radius-card)] border border-line-strong bg-surface-user px-3 py-2">
            <div class="mb-1 flex items-center justify-between gap-2 text-[11px] text-ink-soft">
              <span class="font-medium">{t.USER_LABEL}</span>
              <Show when={msg().pending}>
                <span class="text-ink-muted">{t.USER_SENDING}</span>
              </Show>
              <Show when={msg().failed}>
                <span class="text-danger">{t.USER_FAILED}</span>
              </Show>
            </div>
            <p class="whitespace-pre-wrap break-words text-sm text-ink">{msg().text}</p>
            <Show when={msg().attachmentCount > 0}>
              <p class="mt-1 text-xs text-ink-muted">
                {t.USER_ATTACHMENTS.replace("{count}", String(msg().attachmentCount))}
              </p>
            </Show>
          </div>
        )}
      </Show>
      <Show when={props.view.reasoning}>
        <ThinkingBlock text={props.view.reasoning!} />
      </Show>
      <Show when={props.view.monitor}>
        {(m) => <MonitorBadge category={m().category} rule={m().rule} text={m().text} />}
      </Show>
      <Show when={props.view.approval}>
        <ApprovalCard card={props.view.approval!} />
      </Show>
      <Show when={props.view.toolCall}>
        <ToolCard card={props.view.toolCall!} />
      </Show>
      <Show when={props.view.toolResult}>
        <ToolCard card={props.view.toolResult!} />
      </Show>
      <Show when={props.view.image}>
        <ImageAttachment image={props.view.image!} />
      </Show>
      <Show when={!hasCard()}>
        <Show
          when={props.view.isMarkdown}
          fallback={<RowText after={props.view.after} text={props.view.text} />}
        >
          <MarkdownContent text={props.view.text} />
        </Show>
      </Show>
    </div>
  );
};