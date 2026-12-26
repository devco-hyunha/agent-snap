// 대화 검색 타입.
import type { ChatRow } from "./stream.types";

export interface ChatSearchState {
  query: string;
  matches: number[];
  currentIndex: number;
}

export interface ChatSearchStore {
  readonly state: ChatSearchState;
  readonly rows: () => ChatRow[];
  setQuery: (query: string) => void;
  findNext: () => void;
  findPrev: () => void;
}