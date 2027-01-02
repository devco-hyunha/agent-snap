// 메시지 편집·재생성 시 실제 턴 되감기 확인 모달(대화만 기본 + 코드 체크박스 선택).
import { createEffect, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { Button } from "../common/button";
import { ModalShell } from "../common/modal-shell";
import type { RewindConfirmModalProps } from "./rewind-confirm-modal.types.ts";

export const RewindConfirmModal = (props: RewindConfirmModalProps) => {
  const t = getLocale();
  const [draft, setDraft] = createSignal(props.initialPrompt);
  const [restoreCode, setRestoreCode] = createSignal(false);

  createEffect(
    () => props.open,
    (open) => {
      if (open) {
        setDraft(props.initialPrompt);
        setRestoreCode(false);
      }
    },
  );

  return (
    <ModalShell
      open={props.open}
      ariaLabel={t.REWIND_TITLE}
      onClose={props.onCancel}
      panelClass="w-[460px] p-4"
    >
      <div class="mb-2 flex items-center justify-between">
        <h2 class="text-sm font-semibold text-ink">
          {t.REWIND_TITLE} (#{props.turnIndex})
        </h2>
        <Button variant="quiet" onClick={props.onCancel}>
          {t.BTN_CLOSE}
        </Button>
      </div>
      <p class="mb-2 text-xs text-ink-soft">{t.REWIND_DESC}</p>
      <textarea
        rows={4}
        value={draft()}
        class="mb-2 w-full rounded border border-line bg-surface p-2 text-xs text-ink outline-none"
        onInput={(e) => setDraft(e.currentTarget.value)}
      />
      <label class="mb-3 flex items-center gap-2 text-xs text-ink">
        <input
          type="checkbox"
          checked={restoreCode()}
          onChange={(e) => setRestoreCode(e.currentTarget.checked)}
        />
        {t.REWIND_INCLUDE_CODE}
      </label>
      <div class="flex justify-end gap-2">
        <Button variant="quiet" onClick={props.onCancel}>
          {t.BTN_CLOSE}
        </Button>
        <Button
          variant="primary"
          disabled={draft().trim().length === 0}
          onClick={() => props.onConfirm(draft(), restoreCode())}
        >
          {t.REWIND_CONFIRM_BTN}
        </Button>
      </div>
    </ModalShell>
  );
};
