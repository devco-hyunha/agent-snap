// 입력창 키보드(Enter 개행 억제)·붙여넣기·드롭 핸들러 훅
import { onCleanup } from "solid-js";
import { imageItemsFromClipboard, imageItemsFromDrop } from "../../state/prompt/attachments.ts";
import type { PromptStore } from "../../types/prompt.types";
import { isImeKeyEvent } from "../shortcuts/input/is-ime-event.ts";
import type { AutocompleteHandle } from "./autocomplete-popup.types.ts";

export const usePromptInputHandlers = (
  store: PromptStore,
  ac: AutocompleteHandle,
  onExecuteSlash?: (raw: string) => boolean,
) => {
  let textareaEl: HTMLTextAreaElement | undefined;
  let suppressEnterValue: string | null = null;
  let suppressUntil = 0;

  const lockEnterValue = (target: HTMLTextAreaElement | null, nextText: string) => {
    suppressEnterValue = nextText;
    suppressUntil = Date.now() + 150;
    if (target) target.value = nextText;
  };

  const handleKeyDown = (event: KeyboardEvent) => {
    if (isImeKeyEvent(event)) return;
    const target = event.currentTarget as HTMLTextAreaElement | null;
    const acRes = ac.handleKey(event);
    if (acRes.handled) {
      if (acRes.nextText !== undefined) lockEnterValue(target, acRes.nextText);
      return;
    }
    if (event.key !== "Enter" || event.shiftKey) return;
    event.preventDefault();
    if (!onExecuteSlash?.(store.state.text)) {
      void store.submit();
    }
    lockEnterValue(target, "");
    if (target) target.style.height = "auto";
  };

  onCleanup(() => textareaEl?.removeEventListener("keydown", handleKeyDown));

  const bindTextarea = (el: HTMLTextAreaElement) => {
    textareaEl = el;
    el.addEventListener("keydown", handleKeyDown);
  };

  const handleInput = (el: HTMLTextAreaElement) => {
    if (suppressEnterValue !== null && Date.now() < suppressUntil && el.value === `${suppressEnterValue}\n`) {
      el.value = suppressEnterValue;
      suppressEnterValue = null;
      return;
    }
    if (!(store.state.phase === "sending" && el.value.trim().length === 0)) store.setText(el.value);
    el.style.height = "auto";
    el.style.height = `${Math.min(el.scrollHeight, 180)}px`;
  };

  const handlePaste = async (event: ClipboardEvent) => {
    const items = event.clipboardData?.items;
    if (!items) return;
    const collected = await imageItemsFromClipboard(Array.from(items));
    if (collected.length === 0) return;
    event.preventDefault();
    store.addFiles(collected);
  };

  const handleDrop = async (event: DragEvent) => {
    const files = event.dataTransfer?.files;
    if (!files) return;
    event.preventDefault();
    store.addFiles(await imageItemsFromDrop(Array.from(files)));
  };

  return { bindTextarea, handleInput, handlePaste, handleDrop };
};
