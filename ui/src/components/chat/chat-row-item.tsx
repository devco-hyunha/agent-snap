// 대화 행 한 개를 렌더. 사용자 말풍선·카드·이미지·텍스트 분기는 표시 재료 기준.
import { Show } from "solid-js";
import { getLocale } from "../../constants/locale";
import { formatTimestamp } from "../../state/chat/format-time.ts";
import { Button } from "../common/button";
import { ApprovalCard } from "./approval-card";
import { ImageAttachment } from "./image-attachment";
import { MarkdownContent } from "./markdown-content";
import { MonitorBadge } from "./monitor-badge";
import { RowText } from "./row-text";
import { ThinkingBlock } from "./thinking-block";
import { ToolCard } from "./tool-card";
import { UserMessageBubble } from "./user-message-bubble";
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
          <UserMessageBubble
            message={msg()}
            onCopy={props.onCopy}
            onEditResend={props.onEditResend}
            onForkHere={props.onForkHere}
          />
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
          <div class="mt-1 flex items-center gap-1 opacity-70 hover:opacity-100">
            <Show when={formatTimestamp(props.view.timestamp).length > 0}>
              <span class="mr-1 text-[11px] text-ink-muted">{formatTimestamp(props.view.timestamp)}</span>
            </Show>
            <Show when={props.onCopy}>
              <Button variant="quiet" onClick={() => props.onCopy?.(props.view.text)}>
                {t.MSG_COPY}
              </Button>
            </Show>
            <Show when={props.onRegenerate}>
              <Button variant="quiet" onClick={() => props.onRegenerate?.()}>
                {t.MSG_REGENERATE}
              </Button>
            </Show>
            <Show when={props.onForkHere && props.view.turnIndex}>
              {(turnIdx) => (
                <Button variant="quiet" onClick={() => props.onForkHere?.(turnIdx())}>
                  {t.MSG_FORK_HERE}
                </Button>
              )}
            </Show>
          </div>
        </Show>
      </Show>
    </div>
  );
};
