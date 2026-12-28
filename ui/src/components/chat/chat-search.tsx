// 대화 검색 UI. 쿼리 입력과 다음/이전 이동 버튼을 제공한다.
import { Show } from "solid-js";
import { Button } from "@kobalte/core/button";
import { TextField } from "@kobalte/core/text-field";
import { getLocale } from "../../constants/locale";
import type { ChatSearchStore } from "../../types/chat-search.types";

export const ChatSearch = (props: { store: ChatSearchStore }) => {
  const t = getLocale();
  const { store } = props;

  return (
    <div class="flex items-center gap-2 border-b border-line p-2">
      <TextField
        class="flex-1"
        value={store.state.query}
        onChange={(value) => store.setQuery(value)}
      >
        <TextField.Input
          data-chat-search-input="true"
          class="w-full rounded border border-line bg-surface p-1 text-sm text-ink outline-none"
          placeholder={t.ARIA_CHAT_SEARCH}
          aria-label={t.ARIA_CHAT_SEARCH}
        />
      </TextField>
      <Show when={store.state.matches.length > 0}>
        <span class="text-xs text-ink-muted">
          {store.state.currentIndex + 1} / {store.state.matches.length}
        </span>
      </Show>
      <Button
        class="rounded border border-line px-2 py-1 text-xs text-ink"
        onClick={store.findPrev}
        disabled={store.state.matches.length === 0}
      >
        ←
      </Button>
      <Button
        class="rounded border border-line px-2 py-1 text-xs text-ink"
        onClick={store.findNext}
        disabled={store.state.matches.length === 0}
      >
        →
      </Button>
    </div>
  );
};