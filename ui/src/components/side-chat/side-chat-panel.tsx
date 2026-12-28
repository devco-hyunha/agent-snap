// 사이드 채팅 탭 패널. 별도 스레드 메시지 목록과 입력창을 그린다.
import { For, Show } from "@solidjs/web";
import { createEffect, createSignal } from "solid-js";
import { createSideChatStore } from "../../state/side-chat/side-chat.ts";
import { fetchSideMessages, postSideMessage } from "../../services/side-chat.ts";
import { getLocale } from "../../constants/locale";
import { isImeKeyEvent } from "../shortcuts/input/is-ime-event.ts";
import type { SideChatPanelProps } from "./side-chat-panel.types.ts";

/**
 * 사이드 채팅 패널을 그린다. 메시지 목록과 빈 상태 안내, 입력창을 보여준다.
 *
 * @param props - 현재 세션 지목 함수
 * @returns 사이드 채팅 패널
 */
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

  // 선택 세션이 바뀔 때마다 해당 세션의 사이드 채팅 목록을 다시 불러온다.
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
              <div class="mb-2">
                <p class="text-[11px] font-semibold text-ink-soft">{message.role}</p>
                <p class="whitespace-pre-wrap break-words text-xs text-ink">{message.content}</p>
              </div>
            )}
          </For>
        </Show>
        <Show when={store.state.sending}>
          <p class="text-xs text-ink-muted">{t.SIDE_CHAT_LOADING}</p>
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
        <button
          type="button"
          class="text-xs text-ink hover:underline disabled:text-ink-muted"
          disabled={store.state.sending}
          onClick={() => void handleSend()}
        >
          {t.BTN_SEND}
        </button>
      </div>
    </div>
  );
};