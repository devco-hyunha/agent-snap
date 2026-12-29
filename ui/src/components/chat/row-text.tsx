// 행 텍스트 렌더. 0보다 큰 after면 행 번호를 앞에 붙인다.
import { Show } from "solid-js";
import type { RowTextProps } from "./row-text.types.ts";

export const RowText = (props: RowTextProps) => (
  <div class="whitespace-pre-wrap break-words">
    <Show when={props.after > 0}>
      <span class="mr-2 text-xs text-ink-muted">#{props.after}</span>
    </Show>
    {props.text}
  </div>
);