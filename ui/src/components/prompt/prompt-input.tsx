// 입력창 뷰(textarea·전송 버튼·첨부 바·자동완성·큐 카드·하단 툴바)
import { Show, createSignal } from "solid-js";
import { Button } from "../common/button";
import { getLocale } from "../../constants/locale";
import type { PromptStore } from "../../types/prompt.types";
import { AutocompletePopup } from "./autocomplete-popup";
import { PromptAttachmentsBar } from "./prompt-attachments-bar";
import { PromptToolbar } from "./prompt-toolbar";
import { QueueActions } from "./queue-actions";
import { usePromptAutocomplete } from "./use-prompt-autocomplete";
import { usePromptInputHandlers } from "./use-prompt-input-handlers";
import { useSlashExecutor } from "./use-slash-executor";

const BASE_INPUT_CLASS =
  "w-full max-h-[180px] resize-none overflow-y-auto rounded border border-line bg-surface p-2 text-sm text-ink outline-none";

export const PromptInput = (props: {
  store: PromptStore;
  sessionId?: string;
  onHistoryRefresh?: () => void;
  onClearChat?: () => void;
  onNewSession?: () => void;
  onOpenDiff?: () => void;
  onExportChat?: () => void;
}) => {
  const t = getLocale();
  const { store } = props;
  const [cursorPos, setCursorPos] = createSignal<number | undefined>(undefined);
  const slash = useSlashExecutor(store, () => props.sessionId ?? "", {
    onClearChat: props.onClearChat,
    onNewSession: props.onNewSession,
    onOpenDiff: props.onOpenDiff,
    onExportChat: props.onExportChat,
    onHistoryRefresh: props.onHistoryRefresh,
  });
  const ac = usePromptAutocomplete(store, cursorPos, slash.execute);
  const handlers = usePromptInputHandlers(store, ac, setCursorPos, (raw) =>
    slash.execute(raw, ac.customCommands()),
  );

  const handleSendClick = () => {
    if (!slash.execute(store.state.text, ac.customCommands())) void store.submit();
  };

  return (
    <section
      class="flex flex-col gap-1 border-t border-line p-2"
      onDrop={handlers.handleDrop}
      onDragOver={(e) => e.preventDefault()}
    >
      <PromptAttachmentsBar store={store} />
      <Show when={store.state.isRunning}>
        <div class="flex items-center gap-2">
          <Button variant="primary" ariaLabel={t.BTN_INTERRUPT} onClick={() => void store.interrupt()}>
            {t.BTN_INTERRUPT}
          </Button>
        </div>
      </Show>
      <QueueActions
        queueCount={store.state.queueCount}
        queuedMessages={store.state.queuedMessages}
        onEditAt={(i, draft) => void store.updateQueuedMessageAt(i, draft)}
        onCancelAt={(i) => void store.cancelQueuedMessageAt(i)}
        onFlush={() => void store.flushQueue()}
      />
      <AutocompletePopup
        title={ac.trigger()?.kind === "slash" ? t.AUTOCOMPLETE_SLASH_HINT : t.AUTOCOMPLETE_FILE_HINT}
        options={ac.options()}
        activeIndex={ac.activeIndex()}
        onSelect={ac.apply}
      />
      <div class="flex items-end gap-2">
        <textarea
          ref={handlers.bindTextarea}
          class={`flex-1 ${BASE_INPUT_CLASS}`}
          rows={2}
          value={store.state.text}
          placeholder={t.PLACEHOLDER_PROMPT}
          aria-label={t.ARIA_PROMPT}
          onInput={(e) => handlers.handleInput(e.currentTarget)}
          onPaste={handlers.handlePaste}
        />
        <Button variant="primary" disabled={store.state.phase === "sending"} ariaLabel={t.BTN_SEND} onClick={handleSendClick}>
          {t.BTN_SEND}
        </Button>
      </div>
      <PromptToolbar store={store} sessionId={props.sessionId} onHistoryRefresh={props.onHistoryRefresh} />
    </section>
  );
};
