// 입력창 슬래시·커서 기반 다종 `@` 멘션 자동완성 상태와 키보드 탐색 훅.
import { createEffect, createMemo, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { fetchCustomCommands } from "../../services/commands.ts";
import { fetchRecursiveFiles } from "../../services/files.ts";
import {
  applyFileMention,
  detectAutocompleteTrigger,
  filterCustomCommands,
  filterFileSuggestions,
  filterSlashCommands,
} from "../../state/prompt/autocomplete.ts";
import type { CustomCommandItem } from "../../state/prompt/autocomplete.types.ts";
import type { PromptStore } from "../../types/prompt.types";
import type { AutocompleteOption } from "./autocomplete-popup.types";

const STATIC_MENTION_PREFIXES = [
  { value: "__kind:diff", label: "@diff", hint: "Git Diff" },
  { value: "__kind:terminal", label: "@terminal", hint: "Terminal" },
  { value: "__kind:rules", label: "@rules", hint: "AGENTS.md / Rules" },
  { value: "__kind:folder:", label: "@folder:", hint: "Folder" },
  { value: "__kind:symbol:", label: "@symbol:", hint: "Symbol" },
  { value: "__kind:url:", label: "@url:", hint: "URL" },
  { value: "__kind:session:", label: "@session:", hint: "Session" },
] as const;

export const usePromptAutocomplete = (
  store: PromptStore,
  cursorPos: () => number | undefined,
  onExecuteSlash?: (cmd: string, customs: readonly CustomCommandItem[]) => boolean,
) => {
  const t = getLocale();
  const [filePaths, setFilePaths] = createSignal<string[]>([]);
  const [filesLoaded, setFilesLoaded] = createSignal(false);
  const [customCommands, setCustomCommands] = createSignal<readonly CustomCommandItem[]>([]);
  const [commandsLoaded, setCommandsLoaded] = createSignal(false);
  const [activeIndex, setActiveIndex] = createSignal(0);

  const trigger = createMemo(() => detectAutocompleteTrigger(store.state.text, cursorPos()));

  createEffect(
    () => trigger()?.kind,
    (kind) => {
      setActiveIndex(0);
      if (kind === "mention" && !filesLoaded()) {
        setFilesLoaded(true);
        void fetchRecursiveFiles().then(setFilePaths).catch(() => {});
      }
      if (kind === "slash" && !commandsLoaded()) {
        setCommandsLoaded(true);
        void fetchCustomCommands().then(setCustomCommands).catch(() => {});
      }
    },
  );

  const options = createMemo<AutocompleteOption[]>(() => {
    const tr = trigger();
    if (!tr) return [];
    if (tr.kind === "slash") {
      const builtIn = filterSlashCommands(tr.query).map((c) => ({
        value: c.command,
        label: c.command,
        hint: t[c.descKey],
      }));
      const custom = filterCustomCommands(customCommands(), tr.query).map((c) => ({
        value: c.command,
        label: c.command,
        hint: c.description,
      }));
      return [...builtIn, ...custom];
    }
    const kindMatches = STATIC_MENTION_PREFIXES.filter((item) =>
      item.label.slice(1).toLowerCase().includes(tr.query),
    ).map((item) => ({ value: item.value, label: item.label, hint: item.hint }));
    const fileMatches = filterFileSuggestions(filePaths(), tr.query).map((p) => ({
      value: p,
      label: `@${p}`,
    }));
    return [...kindMatches, ...fileMatches].slice(0, 10);
  });

  const apply = (value: string): string => {
    const tr = trigger();
    if (!tr) return store.state.text;
    if (tr.kind === "slash") {
      if (onExecuteSlash?.(value, customCommands())) return "";
      const next = `${value} `;
      store.setText(next);
      return next;
    }
    if (value === "__kind:diff") {
      store.addContextItem({ id: "diff:", label: "@diff", payload: { type: "diff" } });
      const next = applyFileMention(store.state.text, tr.startIndex, "diff", tr.endIndex);
      store.setText(next);
      return next;
    }
    if (value === "__kind:terminal") {
      store.addContextItem({
        id: "terminal:",
        label: "@terminal",
        payload: { type: "terminal", tail_lines: 120 },
      });
      const next = applyFileMention(store.state.text, tr.startIndex, "terminal", tr.endIndex);
      store.setText(next);
      return next;
    }
    if (value === "__kind:rules") {
      store.addContextItem({ id: "rules:", label: "@rules", payload: { type: "rules" } });
      const next = applyFileMention(store.state.text, tr.startIndex, "rules", tr.endIndex);
      store.setText(next);
      return next;
    }
    if (value.startsWith("__kind:")) {
      const prefix = value.slice("__kind:".length);
      const next = `${store.state.text.slice(0, tr.startIndex)}@${prefix}${store.state.text.slice(tr.endIndex)}`;
      store.setText(next);
      return next;
    }
    store.addContextFile(value);
    const next = applyFileMention(store.state.text, tr.startIndex, value, tr.endIndex);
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

  return { trigger, options, activeIndex, apply, handleKey, customCommands };
};
