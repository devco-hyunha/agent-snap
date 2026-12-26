// 대화 검색 store. 쿼리에 따라 일치 행을 찾고 다음/이전으로 이동한다.
import { createSignal, createStore } from "solid-js";
import type {
  ChatSearchState,
  ChatSearchStore,
} from "../../types/chat-search.types";
import type { ChatRow } from "../../types/stream.types";

export const createChatSearchStore = (rowsSignal: () => ChatRow[]): ChatSearchStore => {
  const [state, setState] = createStore<ChatSearchState>({
    query: "",
    matches: [],
    currentIndex: -1,
  });

  const [rows] = createSignal<ChatRow[]>(rowsSignal());

  const setQuery = (query: string) => {
    setState((s) => {
      s.query = query;
      s.matches = query
        ? rows()
            .map((row, idx) => ({ row, idx }))
            .filter(({ row }) => row.text.toLowerCase().includes(query.toLowerCase()))
            .map(({ idx }) => idx)
        : [];
      s.currentIndex = s.matches.length > 0 ? 0 : -1;
    });
  };

  const findNext = () => {
    setState((s) => {
      if (s.matches.length === 0) return;
      s.currentIndex = (s.currentIndex + 1) % s.matches.length;
    });
  };

  const findPrev = () => {
    setState((s) => {
      if (s.matches.length === 0) return;
      s.currentIndex =
        (s.currentIndex - 1 + s.matches.length) % s.matches.length;
    });
  };

  return {
    get state() {
      return state;
    },
    get rows() {
      return rows;
    },
    setQuery,
    findNext,
    findPrev,
  };
};