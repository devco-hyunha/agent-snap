// 중앙 대화 뷰(가상화 행 + 꼬리 행 상시 렌더 + SSE/오류 배너 + 내보내기 + 되감기 모달)
import { For, Show, createEffect, createSignal, onCleanup } from "solid-js";
import { getLocale } from "../../constants/locale";
import { ROW_HEIGHT } from "../../constants/chat.constants";
import { useAutoScroll } from "../../hooks/scroll";
import { computeVirtualWindow, TAIL_ROWS } from "./virtual-list";
import { Button } from "../common/button";
import { ChatRowItem } from "./chat-row-item";
import { ContextGauge } from "./context-gauge";
import { RewindConfirmModal } from "./rewind-confirm-modal";
import { useChatViewActions } from "./use-chat-view-actions";
import type { ChatViewProps } from "../../types/chat-view.types";

export const ChatView = (props: ChatViewProps) => {
  const t = getLocale();
  const { autoScroll, handleScroll } = useAutoScroll();
  const [scrollTop, setScrollTop] = createSignal(0);
  const [viewportHeight, setViewportHeight] = createSignal(0);
  const [container, setContainer] = createSignal<HTMLElement | undefined>(undefined);
  const actions = useChatViewActions(
    () => props.store,
    () => props.promptStore,
    () => props.sessionId ?? "",
    props.onSelectSession,
    props.onHistoryRefresh,
  );

  createEffect(
    () => (autoScroll() ? `${props.store.state.rows.length}:${props.store.state.lastAfter}` : ""),
    (token) => {
      const el = token ? document.getElementById("chat-scroll-container") : null;
      if (el) el.scrollTop = el.scrollHeight;
    },
  );

  const activeMatchIndex = () => {
    const s = props.searchStore?.state;
    return !s || s.currentIndex < 0 ? -1 : (s.matches[s.currentIndex] ?? -1);
  };
  const isMatchedIndex = (i: number) => props.searchStore?.state.matches.includes(i) ?? false;

  createEffect(
    () => activeMatchIndex(),
    (idx) => {
      const el = idx >= 0 ? document.getElementById("chat-scroll-container") : null;
      if (el) el.scrollTop = Math.max(0, idx * ROW_HEIGHT - viewportHeight() / 2);
    },
  );

  createEffect(
    () => container(),
    (el) => {
      if (!el) return;
      const obs = new ResizeObserver((entries) => setViewportHeight(entries[0].contentRect.height));
      obs.observe(el);
      onCleanup(() => obs.disconnect());
    },
  );

  const win = () => computeVirtualWindow(props.store.state.rows.length, scrollTop(), viewportHeight());
  const tailStart = () => Math.max(0, props.store.state.rows.length - TAIL_ROWS);
  const isDisconnected = () => !props.store.state.connected && props.store.state.rows.length > 0;

  return (
    <main
      id="chat-scroll-container"
      ref={setContainer}
      class="relative flex h-full flex-col overflow-y-auto p-4"
      aria-label={t.ARIA_CHAT}
      onScroll={(e) => { handleScroll(e); setScrollTop((e.target as HTMLElement).scrollTop); }}
    >
      <Show when={isDisconnected() && (props.sessionId ?? "").length > 0}>
        <div class="mb-2 flex items-center justify-between rounded-[var(--radius-control)] border border-danger/40 bg-danger/10 px-3 py-1.5 text-xs text-danger" role="alert">
          <span>{t.BANNER_SSE_DISCONNECTED}</span>
          <Show when={props.onReconnectStream}>
            <Button variant="chip" onClick={() => props.onReconnectStream?.()}>
              {t.BANNER_SSE_RECONNECT}
            </Button>
          </Show>
        </div>
      </Show>
      <Show when={props.promptStore.state.lastFailed !== null}>
        <div class="mb-2 flex items-center justify-between rounded-[var(--radius-control)] border border-danger/40 bg-danger/10 px-3 py-1.5 text-xs text-danger" role="alert">
          <span>{t.BANNER_ERROR_DETAIL}</span>
          <Button variant="outline" onClick={() => void props.promptStore.retryFailedTurn()}>
            {t.BTN_RETRY}
          </Button>
        </div>
      </Show>
      <Show when={props.promptStore.state.isRunning}>
        <div class="sticky top-0 z-10 flex items-center gap-2 rounded-[var(--radius-control)] border border-line bg-surface-raised px-2 py-1 text-xs text-ink-soft" role="status">
          <span class="inline-block h-2 w-2 animate-pulse rounded-full bg-accent" />
          {t.STATUS_WAITING_RESPONSE}
        </div>
      </Show>
      <Show when={props.store.state.rows.length === 0}>
        <p class="text-sm text-ink-muted">{t.CHAT_EMPTY}</p>
      </Show>
      <Show when={props.store.state.rows.length > 0}>
        <div class="mb-2 flex justify-end gap-1.5">
          <Button variant="chip" class="text-ink-soft" onClick={() => actions.exportChat("md")}>
            {t.EXPORT_MD_BTN}
          </Button>
          <Button variant="chip" class="text-ink-soft" onClick={() => actions.exportChat("json")}>
            {t.EXPORT_JSON_BTN}
          </Button>
        </div>
        <div class="shrink-0" style={{ height: `${win().padTop}px` }} />
        <For each={props.store.state.rows.slice(win().start, win().end)}>
          {(row, idx) => {
            const abs = () => win().start + idx();
            return (
              <ChatRowItem
                view={actions.viewOf(row)}
                matched={isMatchedIndex(abs())}
                activeMatch={activeMatchIndex() === abs()}
                onCopy={actions.copyText}
                onEditResend={(text) => actions.openEditRewind(abs(), text)}
                onRegenerate={() => actions.openRegenerateRewind(abs())}
                onForkHere={actions.forkFromTurn}
              />
            );
          }}
        </For>
        <div class="shrink-0" style={{ height: `${win().padBottom}px` }} />
        <For each={props.store.state.rows.slice(tailStart())}>
          {(row, idx) => {
            const abs = () => tailStart() + idx();
            return (
              <ChatRowItem
                view={actions.viewOf(row)}
                matched={isMatchedIndex(abs())}
                activeMatch={activeMatchIndex() === abs()}
                onCopy={actions.copyText}
                onEditResend={(text) => actions.openEditRewind(abs(), text)}
                onRegenerate={() => actions.openRegenerateRewind(abs())}
                onForkHere={actions.forkFromTurn}
              />
            );
          }}
        </For>
        <ContextGauge
          rows={props.store.state.rows}
          isRunning={props.promptStore.state.isRunning}
          promptTokens={props.promptTokens}
          contextWindow={props.contextWindow}
          onCompact={actions.compact}
        />
      </Show>
      <RewindConfirmModal
        open={actions.pendingRewind() !== null}
        initialPrompt={actions.pendingRewind()?.prompt ?? ""}
        turnIndex={actions.pendingRewind()?.turnIndex ?? 1}
        onCancel={actions.cancelRewind}
        onConfirm={(prompt, restoreCode) => void actions.confirmRewind(prompt, restoreCode)}
      />
    </main>
  );
};
