// 이미지 첨부 표시 UI. 매직 바이트로 첨부된 이미지를 표시한다.
import { Show } from "solid-js";
import { getLocale } from "../../constants/locale";
import type { ImageAttachmentProps } from "../../types/image-attachment.types";

export const ImageAttachment = (props: ImageAttachmentProps) => {
  const t = getLocale();

  return (
    <Show
      when={props.image.overLimit}
      fallback={
        <div class="rounded border border-line p-2">
          <p class="mb-1 text-xs text-ink-muted">{props.image.name}</p>
          <img
            src={`data:${props.image.mediaType};base64,${props.image.data}`}
            alt={props.image.name}
            class="max-w-full rounded"
          />
        </div>
      }
    >
      <div class="rounded-[var(--radius-control)] border border-warning/60 bg-warning/10 p-2 text-xs text-ink">
        {t.ATTACH_REJECT_OVER_LIMIT}
      </div>
    </Show>
  );
};