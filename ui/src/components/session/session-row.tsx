// 세션 단일 행. 우클릭 컨텍스트 메뉴(@kobalte/core)와 인라인 이름 편집을 제공.
import { Show, createEffect, createSignal } from "solid-js";
import { ContextMenu } from "@kobalte/core/context-menu";
import { getLocale } from "../../constants/locale";
import { SESSION_MENU_ITEM_CLASS } from "../../constants/session.constants.ts";
import { Button } from "../common/button";
import { SessionStatusDot } from "./session-status-dot";
import type { SessionRowProps } from "./session-row.types";

export const SessionRow = (props: SessionRowProps) => {
  const t = getLocale();
  const [draft, setDraft] = createSignal(props.label);
  let inputRef: HTMLInputElement | undefined;

  createEffect(
    () => props.editing,
    (editing) => {
      if (editing) {
        setDraft(props.label);
        queueMicrotask(() => {
          inputRef?.focus();
          inputRef?.select();
        });
      }
    },
  );

  const commit = () => {
    const trimmed = draft().trim();
    if (trimmed.length > 0 && trimmed !== props.label) {
      props.onCommitRename(props.id, trimmed);
    } else {
      props.onCancelRename();
    }
  };

  return (
    <li class="flex min-w-0 items-center overflow-hidden">
      <Show
        when={!props.editing}
        fallback={
          <input
            ref={inputRef}
            type="text"
            value={draft()}
            placeholder={t.SESSION_RENAME_PLACEHOLDER}
            class="w-full min-w-0 rounded-[var(--radius-control)] border border-accent bg-surface px-2 py-1 text-xs text-ink outline-none"
            onInput={(e) => setDraft(e.currentTarget.value)}
            onBlur={commit}
            onKeyDown={(e) => {
              if (e.key === "Enter") { e.preventDefault(); commit(); }
              else if (e.key === "Escape") { e.preventDefault(); props.onCancelRename(); }
            }}
          />
        }
      >
        <ContextMenu>
          <ContextMenu.Trigger class="flex min-w-0 flex-1 items-center overflow-hidden">
            <Button
              variant="listRow"
              selected={props.selected}
              title={props.id}
              onClick={() => props.onSelect(props.id)}
            >
              <span class="flex min-w-0 items-center gap-1.5">
                <SessionStatusDot status={props.status} />
                <span class="truncate">{props.pinned ? `★ ${props.label}` : props.label}</span>
              </span>
            </Button>
          </ContextMenu.Trigger>
          <ContextMenu.Portal>
            <ContextMenu.Content class="z-50 min-w-[140px] rounded-[var(--radius-card)] border border-line-strong bg-surface-overlay p-1 shadow-lg outline-none">
              <ContextMenu.Item class={SESSION_MENU_ITEM_CLASS} onSelect={() => props.onStartRename(props.id)}>
                {t.BTN_RENAME_SESSION}
              </ContextMenu.Item>
              <ContextMenu.Item class={SESSION_MENU_ITEM_CLASS} onSelect={() => props.onCopyId(props.id)}>
                {t.SESSION_MENU_COPY_ID}
              </ContextMenu.Item>
              <ContextMenu.Item class={SESSION_MENU_ITEM_CLASS} onSelect={() => props.onTogglePin(props.id)}>
                {props.pinned ? t.SESSION_MENU_UNPIN : t.SESSION_MENU_PIN}
              </ContextMenu.Item>
              <ContextMenu.Item class={SESSION_MENU_ITEM_CLASS} onSelect={() => props.onFork(props.id)}>
                {t.SESSION_MENU_FORK}
              </ContextMenu.Item>
              <ContextMenu.Separator class="my-1 h-px bg-line" />
              <ContextMenu.Item
                class="cursor-pointer rounded-[var(--radius-control)] px-2 py-1 text-xs text-danger outline-none data-[highlighted]:bg-surface-raised"
                onSelect={() => props.onArchive(props.id)}
              >
                {t.BTN_ARCHIVE_SESSION}
              </ContextMenu.Item>
            </ContextMenu.Content>
          </ContextMenu.Portal>
        </ContextMenu>
      </Show>
    </li>
  );
};
