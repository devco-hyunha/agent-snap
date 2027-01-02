// 파일 코드 편집기(CodeMirror 6 바닐라 직접 마운트·언어 동적 로드·Ctrl+S 저장·선택 영역 첨부)
import { Show, createEffect, createSignal, onCleanup } from "solid-js";
import { Compartment, EditorState } from "@codemirror/state";
import { EditorView, keymap, lineNumbers } from "@codemirror/view";
import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { defaultHighlightStyle, syntaxHighlighting } from "@codemirror/language";
import { searchKeymap } from "@codemirror/search";
import { getLocale } from "../../constants/locale";
import { writeFileContent } from "../../services/file-ops.ts";
import { loadCodeMirrorLanguage } from "../../state/files/cm-language.ts";
import { useToast } from "../../state/toast/toast.ts";
import { Button } from "../common/button";
import type { FileCodeViewerProps } from "./file-code-viewer.types.ts";

export const FileCodeViewer = (props: FileCodeViewerProps) => {
  const t = getLocale();
  const toast = useToast();
  const [dirty, setDirty] = createSignal(false);
  const [saving, setSaving] = createSignal(false);
  const [selectionRange, setSelectionRange] = createSignal<{ start: number; end: number } | null>(null);
  let hostRef: HTMLDivElement | undefined;
  let viewRef: EditorView | null = null;
  const langCompartment = new Compartment();

  const handleSave = async () => {
    const path = props.selectedPath;
    if (!path || !viewRef || props.truncated || saving()) return;
    setSaving(true);
    try {
      const res = await writeFileContent(path, viewRef.state.doc.toString());
      if (res.ok) {
        setDirty(false);
        toast.showInfo(t.FILE_SAVED);
        props.onSaved?.();
      } else if (res.conflict) {
        toast.showError(t.FILE_SAVE_CONFLICT);
      } else {
        toast.showError(t.FILE_SAVE_FAILED);
      }
    } finally {
      setSaving(false);
    }
  };

  createEffect(
    () => ({ path: props.selectedPath, content: props.content, truncated: props.truncated }),
    ({ path, content, truncated }) => {
      if (!hostRef || content === null) {
        viewRef?.destroy();
        viewRef = null;
        setDirty(false);
        setSelectionRange(null);
        return;
      }
      let disposed = false;
      setDirty(false);
      setSelectionRange(null);

      const state = EditorState.create({
        doc: content,
        extensions: [
          lineNumbers(),
          history(),
          syntaxHighlighting(defaultHighlightStyle),
          langCompartment.of([]),
          EditorState.readOnly.of(truncated),
          keymap.of([
            { key: "Mod-s", run: () => { void handleSave(); return true; } },
            ...defaultKeymap,
            ...historyKeymap,
            ...searchKeymap,
          ]),
          EditorView.updateListener.of((update) => {
            if (update.docChanged) setDirty(true);
            if (update.selectionSet) {
              const sel = update.state.selection.main;
              if (sel.empty) {
                setSelectionRange(null);
              } else {
                const start = update.state.doc.lineAt(sel.from).number;
                const end = update.state.doc.lineAt(sel.to).number;
                setSelectionRange({ start, end });
              }
            }
          }),
          EditorView.theme({
            "&": { height: "100%", fontSize: "12px", backgroundColor: "transparent" },
            ".cm-scroller": { overflow: "auto", fontFamily: "ui-monospace, monospace" },
          }),
        ],
      });

      const view = new EditorView({ state, parent: hostRef });
      viewRef = view;

      void loadCodeMirrorLanguage(path).then((ext) => {
        if (!disposed && viewRef === view) {
          view.dispatch({ effects: langCompartment.reconfigure(ext) });
        }
      });

      onCleanup(() => {
        disposed = true;
        view.destroy();
        if (viewRef === view) viewRef = null;
      });
    },
  );

  const attachCurrentSelection = () => {
    const path = props.selectedPath;
    const range = selectionRange();
    if (!path || !range) return;
    const refText = range.start === range.end ? `@${path}:L${range.start}` : `@${path}:L${range.start}-L${range.end}`;
    props.onAttachSelection?.(refText);
  };

  return (
    <div class="flex min-h-0 flex-1 flex-col overflow-hidden border border-line bg-surface-code">
      <Show when={props.content !== null}>
        <div class="flex shrink-0 items-center justify-between gap-2 border-b border-line bg-surface px-2 py-1 text-[11px]">
          <span class="truncate font-mono text-ink-soft">
            {props.selectedPath}
            <Show when={dirty()}> *</Show>
          </span>
          <div class="flex items-center gap-1">
            <Show when={selectionRange() !== null && props.onAttachSelection}>
              <Button variant="chip" onClick={attachCurrentSelection}>
                {t.BTN_ATTACH_SELECTION}
              </Button>
            </Show>
            <Show when={!props.truncated}>
              <Button variant="primary" disabled={!dirty() || saving()} onClick={() => void handleSave()}>
                {t.BTN_SAVE}
              </Button>
            </Show>
          </div>
        </div>
        <div ref={hostRef} class="min-h-0 flex-1 overflow-hidden text-ink" />
        <Show when={props.truncated}>
          <p class="px-2 pb-2 text-xs text-ink-muted">{t.FILES_TRUNCATED}</p>
        </Show>
      </Show>
    </div>
  );
};
