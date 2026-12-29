// 앱 세션·스트림·프롬프트 런타임 배선 훅.
import { createEffect, createSignal, onCleanup } from "solid-js";
import { getServerToken } from "../../services/auth";
import { deleteJson, postJson, putJson } from "../../services/http.ts";
import { fetchSessionSnapshot } from "../../services/session-history.ts";
import { createStreamStore } from "../chat/stream";
import { createStreamPort } from "../chat/stream/port.ts";
import { createPromptStore } from "../prompt/prompt.ts";
import type { LayoutStore } from "../../types/layout.types";

export const useAppChannel = (store: LayoutStore) => {
  let appliedRowCount = 0;

  const promptStore = createPromptStore({
    sessionId: () => store.layout.selectedSession ?? "",
    send: postJson,
    sendPut: putJson,
    sendDelete: deleteJson,
    onOptimisticUser: (clientId, text, attachmentCount, images) => {
      channel().store.pushOptimisticUser(clientId, text, attachmentCount, images);
    },
    onOptimisticFailed: (clientId) => {
      channel().store.markOptimisticFailed(clientId);
    },
    nudgeStream: () => {
      channel().port.nudge();
    },
  });

  const makeChannel = () => {
    const streamStore = createStreamStore();
    return {
      store: streamStore,
      port: createStreamPort(streamStore, getServerToken, () => promptStore.state.isRunning),
    };
  };

  const [channel, setChannel] = createSignal(makeChannel());
  const [tokenStats, setTokenStats] = createSignal<{ promptTokens?: number; contextWindow?: number }>({});

  // eslint-disable-next-line solid/reactivity -- 스토어 구독 콜백에서 세션 전환 시 최신 채널을 조회.
  const unbindSession = store.onSessionChange((sessionId) => {
    const previous = channel();
    const next = makeChannel();
    previous.port.close();
    appliedRowCount = 0;
    setChannel(next);
    setTokenStats({});
    promptStore.resetRunState();
    if (sessionId) {
      void fetchSessionSnapshot(sessionId).then((snap) => {
        if (store.layout.selectedSession === sessionId) {
          next.store.hydrateHistory(snap.turns);
          setTokenStats({ promptTokens: snap.promptTokens, contextWindow: snap.contextWindow });
        }
      });
      next.port.open(sessionId);
    }
  });
  onCleanup(unbindSession);
  onCleanup(() => channel().port.close());

  createEffect(
    () => channel().store.state.rows.length,
    () => {
      const rows = channel().store.state.rows;
      for (let i = appliedRowCount; i < rows.length; i += 1) {
        const row = rows[i];
        if (row) promptStore.applyStreamEvent(row.kind);
      }
      appliedRowCount = rows.length;
    },
  );

  const refreshHistory = () => {
    const sid = store.layout.selectedSession ?? "";
    if (!sid) return;
    void fetchSessionSnapshot(sid).then((snap) => {
      if (store.layout.selectedSession === sid) {
        channel().store.hydrateHistory(snap.turns);
        setTokenStats({ promptTokens: snap.promptTokens, contextWindow: snap.contextWindow });
      }
    });
  };

  return { channel, promptStore, refreshHistory, tokenStats };
};
