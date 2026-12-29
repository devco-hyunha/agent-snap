// 승인 카드 UI. kind별 제목·배지 분기, 4지 선택(한 번·세션·패턴·거부+메모), Esc 거부, Tab 포커스 트랩 제공.
import { Show, createEffect, createSignal } from "solid-js";
import { Button } from "../common/button";
import { getLocale } from "../../constants/locale";
import {
  approvalKindLabels,
  decideApprovalKeyAction,
  isPatternPersistAllowed,
  nextFocusIndex,
} from "../../state/chat/approval-card-logic.ts";
import type { ApprovalCardProps } from "../../types/tool-card.types";

const FOCUSABLE_SELECTOR = "button:not([disabled]), input:not([disabled])";

export const ApprovalCard = (props: ApprovalCardProps) => {
  const t = getLocale();
  const [rejectNote, setRejectNote] = createSignal("");
  let cardRef: HTMLDivElement | undefined;

  // 대기 상태 마운트 시 카드 컨테이너로 초기 포커스 이동.
  createEffect(
    () => props.card.state,
    (state) => {
      if (state === "pending") cardRef?.focus();
    },
  );

  const handleKeyDown = (event: KeyboardEvent) => {
    const action = decideApprovalKeyAction(event.key, props.card.state, event.shiftKey);
    if (action === "none") return;
    event.preventDefault();
    if (action === "reject") {
      props.card.onReject(rejectNote().trim() || undefined);
      return;
    }
    const focusables = focusableElementsOf(cardRef);
    const currentIndex = focusables.indexOf(document.activeElement as HTMLElement);
    const targetIndex = nextFocusIndex(currentIndex, focusables.length, action === "trap-prev");
    focusables[targetIndex]?.focus();
  };

  const labels = () => approvalKindLabels(props.card.kind, t);
  const decided = () => props.card.state !== "pending";
  const patternAllowed = () => isPatternPersistAllowed(props.card.description);
  const decidedLabel = () =>
    props.card.state === "approved" ? t.APPROVAL_DECIDED_APPROVED : t.APPROVAL_DECIDED_DENIED;

  return (
    <div
      ref={cardRef}
      class="rounded-[var(--radius-card)] border border-warning/60 bg-surface-raised p-3 outline-none focus-visible:ring-1 focus-visible:ring-warning/70"
      role="alertdialog"
      aria-label={labels().title}
      tabindex={-1}
      onKeyDown={handleKeyDown}
    >
      <div class="flex items-center gap-2">
        <span class={`inline-block rounded border px-1.5 py-0.5 text-xs font-medium ${labels().badgeClass}`}>
          {labels().badge}
        </span>
        <p class="text-sm font-semibold text-ink">{labels().title}</p>
      </div>
      <p class="mt-1 text-sm text-ink-soft">{props.card.description}</p>
      {decided() ? (
        <p class="mt-2 text-xs text-ink-soft">{decidedLabel()}</p>
      ) : (
        <div class="mt-2 flex flex-col gap-2">
          <div class="flex flex-wrap gap-2">
            <Button variant="approve" onClick={props.card.onApprove}>
              {t.BTN_APPROVE}
            </Button>
            <Show when={props.card.onApproveSession}>
              <Button variant="approveSession" onClick={props.card.onApproveSession}>
                {t.BTN_APPROVE_SESSION}
              </Button>
            </Show>
            <Show when={props.card.onApprovePattern}>
              <Button
                variant="approvePattern"
                disabled={!patternAllowed()}
                title={patternAllowed() ? undefined : t.APPROVAL_PATTERN_UNSAFE}
                onClick={props.card.onApprovePattern}
              >
                {t.BTN_APPROVE_PATTERN}
              </Button>
            </Show>
            <Button
              variant="deny"
              onClick={() => props.card.onReject(rejectNote().trim() || undefined)}
            >
              {t.BTN_REJECT}
            </Button>
          </div>
          <input
            type="text"
            value={rejectNote()}
            onInput={(e) => setRejectNote((e.target as HTMLInputElement).value)}
            placeholder={t.APPROVAL_REJECT_NOTE_PLACEHOLDER}
            class="w-full rounded-[var(--radius-control)] border border-line bg-surface px-2 py-1 text-xs text-ink outline-none focus:border-line-strong"
          />
        </div>
      )}
    </div>
  );
};

// 카드 내부의 활성 포커스 대상 목록 조회.
const focusableElementsOf = (container: HTMLElement | undefined): HTMLElement[] => {
  if (!container) return [];
  return Array.from(container.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR));
};
