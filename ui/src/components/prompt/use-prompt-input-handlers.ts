// 입력창 키보드(Enter 개행 억제·히스토리 ↑/↓)·붙여넣기·일반/이미지 파일 드롭 핸들러 훅
import { onCleanup } from "solid-js";
import { getLocale } from "../../constants/locale";
import { PASTE_SNIPPET_MIN_LINES } from "../../constants/prompt.constants.ts";
import { imageItemsFromClipboard, imageItemsFromDrop } from "../../state/prompt/attachments.ts";
import {
  createInitialHistory,
  navigateHistory,
  pushHistoryEntry,
} from "../../state/prompt/history.ts";
import { useToast } from "../../state/toast/toast.ts";
import type { PromptStore } from "../../types/prompt.types";
import { isImeKeyEvent } from "../shortcuts/input/is-ime-event.ts";
import type { AutocompleteHandle } from "./autocomplete-popup.types.ts";

export const usePromptInputHandlers = (
  store: PromptStore,
  ac: AutocompleteHandle,
  onCursorChange: (pos: number) => void,
  onExecuteSlash?: (raw: string) => boolean,
) => {
  const t = getLocale();
  const toast = useToast();
  let textareaEl: HTMLTextAreaElement | undefined;
  let suppressEnterValue: string | null = null;
  let suppressUntil = 0;
  let historyState = createInitialHistory();

  const lockEnterValue = (target: HTMLTextAreaElement | null, nextText: string) => {
    suppressEnterValue = nextText;
    suppressUntil = Date.now() + 150;
    if (target) target.value = nextText;
  };

  const isOnFirstLine = (el: HTMLTextAreaElement): boolean =>
    !el.value.slice(0, el.selectionStart).includes("\n");

  const isOnLastLine = (el: HTMLTextAreaElement): boolean =>
    !el.value.slice(el.selectionEnd).includes("\n");

  const handleKeyDown = (event: KeyboardEvent) => {
    if (isImeKeyEvent(event)) return;
    const target = event.currentTarget as HTMLTextAreaElement | null;
    const acRes = ac.handleKey(event);
    if (acRes.handled) {
      if (acRes.nextText !== undefined) lockEnterValue(target, acRes.nextText);
      return;
    }
    if (target && (event.key === "ArrowUp" || event.key === "ArrowDown") && !event.shiftKey) {
      const dir = event.key === "ArrowUp" ? "up" : "down";
      const canNav = dir === "up" ? isOnFirstLine(target) : isOnLastLine(target);
      if (canNav) {
        const nav = navigateHistory(historyState, dir, store.state.text);
        if (nav) {
          event.preventDefault();
          historyState = nav.state;
          store.setText(nav.text);
          target.value = nav.text;
          onCursorChange(nav.text.length);
          return;
        }
      }
    }
    if (event.key !== "Enter" || event.shiftKey) return;
    event.preventDefault();
    const submitted = store.state.text;
    historyState = pushHistoryEntry(historyState, submitted);
    if (!onExecuteSlash?.(submitted)) {
      void store.submit();
    }
    lockEnterValue(target, "");
    if (target) target.style.height = "auto";
  };

  const handleCursorSync = (event: Event) => {
    const el = event.currentTarget as HTMLTextAreaElement | null;
    if (el) onCursorChange(el.selectionStart ?? el.value.length);
  };

  onCleanup(() => {
    textareaEl?.removeEventListener("keydown", handleKeyDown);
    textareaEl?.removeEventListener("keyup", handleCursorSync);
    textareaEl?.removeEventListener("click", handleCursorSync);
  });

  const bindTextarea = (el: HTMLTextAreaElement) => {
    textareaEl = el;
    el.addEventListener("keydown", handleKeyDown);
    el.addEventListener("keyup", handleCursorSync);
    el.addEventListener("click", handleCursorSync);
  };

  const handleInput = (el: HTMLTextAreaElement) => {
    if (suppressEnterValue !== null && Date.now() < suppressUntil && el.value === `${suppressEnterValue}\n`) {
      el.value = suppressEnterValue;
      suppressEnterValue = null;
      return;
    }
    if (!(store.state.phase === "sending" && el.value.trim().length === 0)) store.setText(el.value);
    onCursorChange(el.selectionStart ?? el.value.length);
    el.style.height = "auto";
    el.style.height = `${Math.min(el.scrollHeight, 180)}px`;
  };

  const handlePaste = async (event: ClipboardEvent) => {
    const items = event.clipboardData?.items;
    if (!items) return;
    const collected = await imageItemsFromClipboard(Array.from(items));
    if (collected.length > 0) {
      event.preventDefault();
      store.addFiles(collected);
      return;
    }
    const text = event.clipboardData?.getData("text/plain") ?? "";
    const lineCount = text.split("\n").length;
    if (lineCount >= PASTE_SNIPPET_MIN_LINES && store.state.text.trim().length === 0) {
      event.preventDefault();
      store.setText(`\`\`\`\n${text}\n\`\`\`\n`);
      toast.showInfo(t.SNIPPET_ATTACHED);
    }
  };

  const handleDrop = async (event: DragEvent) => {
    const fileList = event.dataTransfer?.files;
    if (!fileList || fileList.length === 0) return;
    event.preventDefault();
    const files = Array.from(fileList);
    const images = files.filter((f) => f.type.startsWith("image/"));
    const nonImages = files.filter((f) => !f.type.startsWith("image/"));
    if (images.length > 0) {
      store.addFiles(await imageItemsFromDrop(images));
    }
    for (const file of nonImages.slice(0, 5)) {
      if (file.size <= 32 * 1024) {
        const text = await file.text().catch(() => "");
        if (text.length > 0) {
          const prev = store.state.text;
          const block = `\`\`\`${file.name}\n${text}\n\`\`\``;
          store.setText(prev.trim().length > 0 ? `${prev}\n${block}\n` : `${block}\n`);
        }
      }
    }
  };

  return { bindTextarea, handleInput, handlePaste, handleDrop };
};
