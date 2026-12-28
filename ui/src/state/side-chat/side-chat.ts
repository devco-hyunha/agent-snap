// 사이드 채팅 탭 상태 store. 메시지 로드와 전송을 한 곳에서 관리한다.
import { createStore } from "solid-js";
import type {
  SideChatService,
  SideChatState,
  SideChatStore,
} from "../../types/side-chat.types.ts";

export const createSideChatStore = (service: SideChatService): SideChatStore => {
  const [state, setState] = createStore<SideChatState>({
    messages: [],
    loading: false,
    sending: false,
  });

  const refresh = async (sessionId: string): Promise<void> => {
    setState((s) => { s.loading = true; });
    try {
      const res = await service.list(sessionId);
      setState((s) => { s.messages = res.messages; });
    } finally {
      setState((s) => { s.loading = false; });
    }
  };

  const send = async (sessionId: string, text: string): Promise<void> => {
    if (text.trim().length === 0) return;
    setState((s) => { s.sending = true; });
    try {
      const res = await service.send(sessionId, text);
      setState((s) => { s.messages = res.messages; });
    } finally {
      setState((s) => { s.sending = false; });
    }
  };

  return {
    get state() {
      return state;
    },
    refresh,
    send,
  };
};