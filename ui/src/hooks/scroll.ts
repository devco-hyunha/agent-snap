// 자동 스크롤 훅.
import { createSignal } from "solid-js";
import { SCROLL_BOTTOM_THRESHOLD } from "../constants/chat.constants";

export const useAutoScroll = () => {
  const [autoScroll, setAutoScroll] = createSignal(true);

  const handleScroll = (event: Event) => {
    const target = event.target as HTMLElement;
    if (!target) return;
    const { scrollTop, scrollHeight, clientHeight } = target;
    const atBottom = scrollHeight - scrollTop - clientHeight < SCROLL_BOTTOM_THRESHOLD;
    setAutoScroll(atBottom);
  };

  return { autoScroll, handleScroll };
};
