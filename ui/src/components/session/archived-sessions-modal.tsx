// 보관된 세션 목록 조회 및 원클릭 복원 모달.
import { For, Show } from "solid-js";
import { getLocale } from "../../constants/locale";
import { Button } from "../common/button";
import { ModalShell } from "../common/modal-shell";
import type { ArchivedSessionsModalProps } from "./archived-sessions-modal.types";

export const ArchivedSessionsModal = (props: ArchivedSessionsModalProps) => {
  const t = getLocale();
  return (
    <ModalShell
      open={props.open}
      ariaLabel={t.SESSION_ARCHIVED_TITLE}
      panelClass="w-full max-w-md p-4"
      onClose={props.onClose}
    >
      <div class="mb-3 flex items-center justify-between">
        <h3 class="text-sm font-semibold text-ink">{t.SESSION_ARCHIVED_TITLE}</h3>
        <Button variant="quiet" onClick={props.onClose}>
          {t.BTN_CLOSE}
        </Button>
      </div>
      <Show
        when={props.items.length > 0}
        fallback={<p class="text-xs text-ink-muted">{t.SESSION_ARCHIVED_EMPTY}</p>}
      >
        <ul class="flex max-h-64 flex-col gap-1 overflow-y-auto">
          <For each={props.items}>
            {(item) => (
              <li class="flex min-w-0 items-center justify-between gap-2 rounded-[var(--radius-control)] border border-line bg-surface-raised px-2 py-1.5">
                <span class="min-w-0 flex-1 truncate text-xs text-ink" title={item.id}>
                  {item.name && item.name.trim().length > 0 ? item.name : item.id}
                </span>
                <Button variant="quiet" onClick={() => props.onRestore(item.id)}>
                  {t.SESSION_RESTORE_BTN}
                </Button>
              </li>
            )}
          </For>
        </ul>
      </Show>
    </ModalShell>
  );
};
