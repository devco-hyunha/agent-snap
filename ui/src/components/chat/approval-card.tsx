// 승인 카드 UI. kind별 제목·배지 분기, 마운트 자동 포커스, Esc 거부, Tab 포커스 트랩 제공.
import { createEffect } from "solid-js";
import { Button } from "@kobalte/core/button";
import { getLocale } from "../../constants/locale";
import {
  approvalKindLabels,
  decideApprovalKeyAction,
  nextFocusIndex,
} from "../../state/chat/approval-card-logic.ts";
import type { ApprovalCardProps } from "../../types/tool-card.types";

const FOCUSABLE_SELECTOR = "button:not([disabled])";

export const ApprovalCard = (props: ApprovalCardProps) => {
  const t = getLocale();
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
      props.card.onReject();
      return;
    }
    const focusables = focusableButtonsOf(cardRef);
    const currentIndex = focusables.indexOf(document.activeElement as HTMLButtonElement);
    const targetIndex = nextFocusIndex(currentIndex, focusables.length, action === "trap-prev");
    focusables[targetIndex]?.focus();
  };

  const labels = () => approvalKindLabels(props.card.kind, t);
  const decided = () => props.card.state !== "pending";
  const decidedLabel = () =>
    props.card.state === "approved" ? t.APPROVAL_DECIDED_APPROVED : t.APPROVAL_DECIDED_DENIED;

  return (
    <div
      ref={cardRef}
      class="rounded border border-amber-500/60 bg-surface p-3 outline-none focus-visible:ring-1 focus-visible:ring-amber-400/70"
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
        <div class="mt-2 flex gap-2">
          <Button
            class="rounded border border-emerald-500/60 bg-emerald-700 px-3 py-1 text-xs font-medium text-ink focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-emerald-400"
            onClick={props.card.onApprove}
          >
            {t.BTN_APPROVE}
          </Button>
          <Button
            class="rounded border border-red-500/60 bg-red-700 px-3 py-1 text-xs font-medium text-ink focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-red-400"
            onClick={props.card.onReject}
          >
            {t.BTN_REJECT}
          </Button>
        </div>
      )}
    </div>
  );
};

// 카드 내부의 활성 버튼 목록 조회.
const focusableButtonsOf = (container: HTMLElement | undefined): HTMLButtonElement[] => {
  if (!container) return [];
  return Array.from(container.querySelectorAll<HTMLButtonElement>(FOCUSABLE_SELECTOR));
};