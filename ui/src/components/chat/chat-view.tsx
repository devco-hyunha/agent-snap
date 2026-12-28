// 중앙 대화 뷰. 보이는 행만 가상화하고 꼬리 행은 항상 그린다. 행 변환은 chat-row-view가 맡는다.
import { For, Show, createEffect, createSignal, onCleanup } from "solid-js";
import { getLocale } from "../../constants/locale";
import { ROW_HEIGHT } from "../../constants/chat.constants";
import { useAutoScroll } from "../../hooks/scroll";
import { computeVirtualWindow, TAIL_ROWS } from "./virtual-list";
import { toChatRowView } from "../../state/chat/chat-row-view.ts";
import { useToast } from "../../state/toast/toast.ts";
import { ApprovalCard } from "./approval-card";
import { ImageAttachment } from "./image-attachment";
import { ToolCard } from "./tool-card";
import type { ChatViewProps } from "../../types/chat-view.types";
import type { ChatRow } from "../../types/stream.types";
import type { ChatRowView } from "../../state/chat/chat-row-view.ts";
import type { ApprovalDecision } from "../../types/prompt.types";

export const ChatView = (props: ChatViewProps) => {
  const t = getLocale();
  const toast = useToast();
  const { autoScroll, handleScroll } = useAutoScroll();
  const [scrollTop, setScrollTop] = createSignal(0);
  const [viewportHeight, setViewportHeight] = createSignal(0);
  const [container, setContainer] = createSignal<HTMLElement | undefined>(undefined);

  // 자동 스크롤 활성 상태에서 행 수 또는 최신 after 커서 변경 시 하단 이동.
  createEffect(
    () => (autoScroll() ? `${props.store.state.rows.length}:${props.store.state.lastAfter}` : ""),
    (token) => {
      if (!token) return;
      const el = document.getElementById("chat-scroll-container");
      if (el) el.scrollTop = el.scrollHeight;
    },
  );

  // 검색 일치 행이 바뀌면 해당 행 위치로 스크롤 이동.
  const activeMatchIndex = () => {
    const search = props.searchStore?.state;
    if (!search || search.currentIndex < 0) return -1;
    return search.matches[search.currentIndex] ?? -1;
  };
  const isMatchedIndex = (index: number) =>
    props.searchStore?.state.matches.includes(index) ?? false;

  createEffect(
    () => activeMatchIndex(),
    (matchIdx) => {
      if (matchIdx < 0) return;
      const el = document.getElementById("chat-scroll-container");
      if (!el) return;
      el.scrollTop = Math.max(0, matchIdx * ROW_HEIGHT - viewportHeight() / 2);
    },
  );

  // 컨테이너 높이를 따라가면 보이는 행 범위를 다시 계산한다.
  createEffect(
    () => container(),
    (el) => {
      if (!el) return;
      const observer = new ResizeObserver((entries) => {
        setViewportHeight(entries[0].contentRect.height);
      });
      observer.observe(el);
      onCleanup(() => observer.disconnect());
    },
  );

  const windowInfo = () =>
    computeVirtualWindow(props.store.state.rows.length, scrollTop(), viewportHeight());
  const tailStart = () => Math.max(0, props.store.state.rows.length - TAIL_ROWS);

  const handleViewScroll = (event: Event) => {
    handleScroll(event);
    const target = event.target as HTMLElement;
    if (target) setScrollTop(target.scrollTop);
  };

  const viewOf = (row: ChatRow): ChatRowView => {
    const view = toChatRowView(row, () => {}, () => {});
    if (view.approval) {
      // 회신은 늘 같은 after의 살아 있는 행에서 키를 다시 읽으므로 낡은 화면이 낡은 키를 보내지 않음.
      const reply = (decision: ApprovalDecision): void => {
        const live = props.store.state.rows.find((item) => item.after === row.after);
        const key = live?.meta?.approvalKey ?? view.approval?.key ?? "";
        if (key.length === 0) return;
        void props.promptStore
          .replyApproval(key, decision)
          .then(() => props.store.resolveApproval(key, decision === "allow"))
          .catch(() => toast.showError(t.APPROVAL_REPLY_FAILED));
      };
      view.approval.onApprove = () => reply("allow");
      view.approval.onReject = () => reply("deny");
    }
    return view;
  };

  return (
    <main
      id="chat-scroll-container"
      ref={setContainer}
      class="relative flex h-full flex-col overflow-y-auto p-4"
      aria-label={t.ARIA_CHAT}
      onScroll={handleViewScroll}
    >
      <Show when={props.promptStore.state.isRunning}>
        <div class="sticky top-0 z-10 flex items-center gap-2 rounded bg-surface px-2 py-1 text-xs text-ink-muted" role="status">
          <span class="inline-block h-2 w-2 animate-pulse rounded-full bg-ink-soft" />
          {t.STATUS_RUNNING}
        </div>
      </Show>
      <Show when={props.store.state.rows.length === 0}>
        <p class="text-sm text-ink-muted">{t.CHAT_EMPTY}</p>
      </Show>
      <Show when={props.store.state.rows.length > 0}>
        <div class="shrink-0" style={{ height: `${windowInfo().padTop}px` }} />
        <For each={props.store.state.rows.slice(windowInfo().start, windowInfo().end)}>
          {(row, idx) => {
            const absoluteIndex = () => windowInfo().start + idx();
            return (
              <ChatRowItem
                view={viewOf(row)}
                matched={isMatchedIndex(absoluteIndex())}
                activeMatch={activeMatchIndex() === absoluteIndex()}
              />
            );
          }}
        </For>
        <div class="shrink-0" style={{ height: `${windowInfo().padBottom}px` }} />
        <For each={props.store.state.rows.slice(tailStart())}>
          {(row, idx) => {
            const absoluteIndex = () => tailStart() + idx();
            return (
              <ChatRowItem
                view={viewOf(row)}
                matched={isMatchedIndex(absoluteIndex())}
                activeMatch={activeMatchIndex() === absoluteIndex()}
              />
            );
          }}
        </For>
        <Show when={props.promptStore.state.lastFailed !== null}>
          <button
            type="button"
            class="mt-1 rounded border border-line px-2 py-0.5 text-xs text-ink"
            onClick={() => void props.promptStore.retryFailedTurn()}
          >
            {t.BTN_RETRY}
          </button>
        </Show>
        <footer class="sticky bottom-0 border-t border-line bg-surface px-2 py-1 text-xs text-ink-muted">
          {t.CONTEXT_FOOTER} {props.store.state.rows.length}
        </footer>
      </Show>
    </main>
  );
};

const ChatRowItem = (props: {
  readonly view: ChatRowView;
  readonly matched: boolean;
  readonly activeMatch: boolean;
}) => {
  const hasCard = () =>
    Boolean(props.view.approval || props.view.toolCall || props.view.toolResult || props.view.image);
  const highlightClass = () => {
    if (props.activeMatch) return "bg-amber-500/20 ring-1 ring-amber-400/70";
    if (props.matched) return "bg-amber-500/10";
    return "";
  };
  return (
    <div
      data-row-after={props.view.after}
      class={`border-b border-line py-1 text-sm text-ink ${highlightClass()}`}
    >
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
        <RowText after={props.view.after} text={props.view.text} />
      </Show>
    </div>
  );
};

const RowText = (props: { readonly after: number; readonly text: string }) => (
  <span>
    <span class="mr-2 text-xs text-ink-muted">#{props.after}</span>
    {props.text}
  </span>
);