// 입력창 첨부(이미지 + 컨텍스트 파일 + 다종 컨텍스트 항목) 칩 및 거부 사유 표시 바.
import { For, Show } from "solid-js";
import { getLocale } from "../../constants/locale";
import { Button } from "../common/button";
import type { PromptStoreOnlyProps } from "./prompt-store-only.types.ts";

export const PromptAttachmentsBar = (props: PromptStoreOnlyProps) => {
  const t = getLocale();
  const hasAny = () =>
    props.store.state.attachments.length > 0 ||
    props.store.state.contextFiles.length > 0 ||
    props.store.state.contextItems.length > 0;
  return (
    <>
      <Show when={hasAny()}>
        <div class="flex flex-wrap gap-1">
          <For each={props.store.state.contextFiles}>
            {(path) => (
              <span class="inline-flex items-center gap-1 rounded border border-accent/40 bg-surface-raised px-2 py-0.5 font-mono text-xs text-ink">
                @{path}
                <Button
                  variant="quiet"
                  ariaLabel={t.BTN_ATTACHMENT_REMOVE}
                  onClick={() => props.store.removeContextFile(path)}
                >
                  ×
                </Button>
              </span>
            )}
          </For>
          <For each={props.store.state.contextItems}>
            {(chip) => (
              <span class="inline-flex items-center gap-1 rounded border border-line-strong bg-surface-raised px-2 py-0.5 font-mono text-xs text-ink">
                {chip.label}
                <Button
                  variant="quiet"
                  ariaLabel={t.BTN_ATTACHMENT_REMOVE}
                  onClick={() => props.store.removeContextItem(chip.id)}
                >
                  ×
                </Button>
              </span>
            )}
          </For>
          <For each={props.store.state.attachments}>
            {(attachment, index) => (
              <span class="inline-flex items-center gap-1 rounded bg-line px-2 py-0.5 text-xs text-ink-soft">
                {attachment.name}
                <Button
                  variant="quiet"
                  ariaLabel={t.BTN_ATTACHMENT_REMOVE}
                  onClick={() => props.store.removeAttachment(index())}
                >
                  ×
                </Button>
              </span>
            )}
          </For>
        </div>
      </Show>
      <Show when={props.store.state.rejections.length > 0}>
        <p class="text-xs text-ink-muted" role="alert">
          {props.store.state.rejections.map((key) => t[key]).join(", ")}
        </p>
      </Show>
    </>
  );
};
