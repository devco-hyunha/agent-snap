// 공통 모달 셸. ARIA 다이얼로그 속성, Esc 닫기, 닫힘 후 트리거 포커스 복귀를 제공.
import { createEffect, onCleanup, Show } from "solid-js";
import { restoreFocusTo, shouldCloseModalOnKey } from "../../state/common/modal-focus.ts";
import { isImeKeyEvent } from "../shortcuts/input/is-ime-event.ts";
import type { ModalShellProps } from "./modal-shell.types.ts";

export const ModalShell = (props: ModalShellProps) => {
  let previousFocus: HTMLElement | null = null;
  let dialogRef: HTMLDivElement | undefined;

  createEffect(
    () => props.open,
    (open) => {
      if (open) {
        const active = document.activeElement;
        previousFocus = active instanceof HTMLElement ? active : null;
        // 다이얼로그 내부에 autofocus 요소가 없으면 컨테이너로 포커스를 이동.
        queueMicrotask(() => {
          if (dialogRef && !dialogRef.contains(document.activeElement)) {
            dialogRef.focus();
          }
        });
      } else if (previousFocus) {
        restoreFocusTo(previousFocus);
        previousFocus = null;
      }
    },
  );

  onCleanup(() => {
    if (previousFocus) {
      restoreFocusTo(previousFocus);
      previousFocus = null;
    }
  });

  const handleKeyDown = (event: KeyboardEvent) => {
    if (shouldCloseModalOnKey(event.key, isImeKeyEvent(event))) {
      event.preventDefault();
      event.stopPropagation();
      props.onClose();
    }
  };

  const alignClass = () => (props.align === "top" ? "items-start pt-20" : "items-center");

  return (
    <Show when={props.open}>
      <div
        class={`fixed inset-0 z-50 flex justify-center bg-backdrop ${alignClass()}`}
        onClick={props.onClose}
      >
        <div
          ref={dialogRef}
          role="dialog"
          aria-modal="true"
          aria-label={props.ariaLabel}
          tabindex={-1}
          class={`rounded-[var(--radius-card)] border border-line-strong bg-surface-overlay shadow-lg outline-none ${props.panelClass ?? ""}`}
          onClick={(e) => e.stopPropagation()}
          onKeyDown={handleKeyDown}
        >
          {props.children}
        </div>
      </div>
    </Show>
  );
};
