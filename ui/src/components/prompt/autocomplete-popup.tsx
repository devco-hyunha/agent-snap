// 입력창 상단 자동완성 팝업(`/` 명령 · `@파일` 멘션 공용).
import { For, Show } from "solid-js";
import type { AutocompletePopupProps } from "./autocomplete-popup.types";

export const AutocompletePopup = (props: AutocompletePopupProps) => (
  <Show when={props.options.length > 0}>
    <div
      role="listbox"
      aria-label={props.title}
      class="mb-1 max-h-44 overflow-y-auto rounded-[var(--radius-card)] border border-line-strong bg-surface-overlay p-1 shadow-lg"
    >
      <div class="px-2 py-0.5 text-[10px] font-semibold uppercase tracking-wide text-ink-muted">
        {props.title}
      </div>
      <For each={props.options}>
        {(opt, idx) => (
          <button
            type="button"
            role="option"
            aria-selected={idx() === props.activeIndex ? "true" : "false"}
            class={`flex w-full items-center justify-between gap-2 rounded-[var(--radius-control)] px-2 py-1 text-left text-xs ${
              idx() === props.activeIndex
                ? "bg-surface-raised text-ink"
                : "text-ink-soft hover:bg-surface-raised"
            }`}
            onMouseDown={(e) => {
              e.preventDefault();
              props.onSelect(opt.value);
            }}
          >
            <span class="min-w-0 truncate font-mono">{opt.label}</span>
            <Show when={opt.hint}>
              {(hint) => <span class="shrink-0 text-[11px] text-ink-muted">{hint()}</span>}
            </Show>
          </button>
        )}
      </For>
    </div>
  </Show>
);
