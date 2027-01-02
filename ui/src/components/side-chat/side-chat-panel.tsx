// 사이드 채팅 탭 패널. MarkdownContent 직접 재사용·스트리밍 표시·메인 대화 승격.
import { For, Show } from "@solidjs/web";
import { createEffect, createSignal } from "solid-js";
import { createSideChatStore } from "../../state/side-chat/side-chat.ts";
import { fetchSideMessages, postSideMessage } from "../../services/side-chat.ts";
import { getLocale } from "../../constants/locale";
import { MarkdownContent } from "../chat/markdown-content.tsx";
import { Button } from "../common/button";
import { isImeKeyEvent } from "../shortcuts/input/is-ime-event.ts";
import type { SideChatPanelProps } from "./side-chat-panel.types.ts";

export const SideChatPanel = (props: SideChatPanelProps) => {
  const t = getLocale();
  const store = createSideChatStore({ list: fetchSideMessages, send: postSideMessage });
  const [draft, setDraft] = createSignal("");

  const handleSend = async (): Promise<void> => {
    const sessionId = props.getSessionId();
    if (sessionId === "" || draft().trim().length === 0) return;
    await store.send(sessionId, draft());
    setDraft("");
  };

  createEffect(
    () => props.getSessionId(),
    (sessionId) => {
      if (sessionId !== "") void store.refresh(sessionId);
    },
  );

  return (
    <div class="flex h-full min-h-0 flex-col" aria-label={t.ARIA_SIDE_CHAT}>
      <div class="min-h-0 flex-1 overflow-auto p-2">
        <Show
          when={store.state.messages.length > 0}
          fallback={<p class="text-xs text-ink-muted">{t.SIDE_CHAT_EMPTY}</p>}
        >
          <For each={store.state.messages}>
            {(message) => (
              <div class="mb-3 rounded border border-line/60 bg-surface-raised/40 p-2">
                <div class="mb-1 flex items-center justify-between">
                  <p class="text-[11px] font-semibold text-ink-soft">{message.role}</p>
                  <Show when={props.onPromoteToMain}>
                    <Button
                      variant="quiet"
                      onClick={() => props.onPromoteToMain?.(message.content)}
                    >
                      {t.SIDE_CHAT_PROMOTE_BTN}
                    </Button>
                  </Show>
                </div>
                <MarkdownContent text={message.content} />
              </div>
            )}
          </For>
        </Show>
        <Show when={store.state.sending}>
          <div class="flex items-center gap-1.5 text-xs text-ink-muted">
            <span class="inline-block h-1.5 w-1.5 animate-pulse rounded-full bg-accent" />
            {t.SIDE_CHAT_LOADING}
          </div>
        </Show>
      </div>
      <div class="flex shrink-0 gap-1 border-t border-line p-2">
        <input
          class="min-w-0 flex-1 border border-line bg-surface px-1 text-xs text-ink"
          placeholder={t.SIDE_CHAT_PLACEHOLDER}
          value={draft()}
          aria-label={t.ARIA_SIDE_CHAT_INPUT}
          onInput={(e) => setDraft(e.currentTarget.value)}
          onKeyDown={(e) => { if (!isImeKeyEvent(e) && e.key === "Enter") void handleSend(); }}
        />
        <Button
          variant="ghost"
          disabled={store.state.sending}
          onClick={() => void handleSend()}
        >
          {t.BTN_SEND}
        </Button>
      </div>
    </div>
  );
};
