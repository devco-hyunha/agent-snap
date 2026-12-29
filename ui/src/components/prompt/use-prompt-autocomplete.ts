// 입력창 슬래시·파일 멘션 자동완성 상태와 키보드 탐색 훅.
import { createEffect, createMemo, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { fetchRecursiveFiles } from "../../services/files.ts";
import {
  applyFileMention,
  detectAutocompleteTrigger,
  filterFileSuggestions,
  filterSlashCommands,
} from "../../state/prompt/autocomplete.ts";
import type { PromptStore } from "../../types/prompt.types";
import type { AutocompleteOption } from "./autocomplete-popup.types";

export const usePromptAutocomplete = (
  store: PromptStore,
  onExecuteSlash?: (cmd: string) => boolean,
) => {
  const t = getLocale();
  const [filePaths, setFilePaths] = createSignal<string[]>([]);
  const [filesLoaded, setFilesLoaded] = createSignal(false);
  const [activeIndex, setActiveIndex] = createSignal(0);

  const trigger = createMemo(() => detectAutocompleteTrigger(store.state.text));

  createEffect(
    () => trigger()?.kind,
    (kind) => {
      setActiveIndex(0);
      if (kind === "file" && !filesLoaded()) {
        setFilesLoaded(true);
        void fetchRecursiveFiles().then(setFilePaths).catch(() => {});
      }
    },
  );

  const options = createMemo<AutocompleteOption[]>(() => {
    const tr = trigger();
    if (!tr) return [];
    if (tr.kind === "slash") {
      return filterSlashCommands(tr.query).map((c) => ({
        value: c.command,
        label: c.command,
        hint: t[c.descKey],
      }));
    }
    return filterFileSuggestions(filePaths(), tr.query).map((p) => ({ value: p, label: `@${p}` }));
  });

  const apply = (value: string): string => {
    const tr = trigger();
    if (!tr) return store.state.text;
    if (tr.kind === "slash") {
      if (onExecuteSlash?.(value)) return "";
      const next = `${value} `;
      store.setText(next);
      return next;
    }
    store.addContextFile(value);
    const next = applyFileMention(store.state.text, tr.startIndex, value);
    store.setText(next);
    return next;
  };

  const handleKey = (event: KeyboardEvent): { handled: true; nextText?: string } | { handled: false } => {
    const opts = options();
    if (opts.length === 0) return { handled: false };
    if (event.key === "ArrowDown") { event.preventDefault(); setActiveIndex((i) => (i + 1) % opts.length); return { handled: true }; }
    if (event.key === "ArrowUp") { event.preventDefault(); setActiveIndex((i) => (i - 1 + opts.length) % opts.length); return { handled: true }; }
    if (event.key === "Tab" || (event.key === "Enter" && !event.shiftKey)) {
      event.preventDefault();
      return { handled: true, nextText: apply(opts[activeIndex()]?.value ?? opts[0].value) };
    }
    if (event.key === "Escape") {
      event.preventDefault();
      const next = `${store.state.text} `;
      store.setText(next);
      return { handled: true, nextText: next };
    }
    return { handled: false };
  };

  return { trigger, options, activeIndex, apply, handleKey };
};
