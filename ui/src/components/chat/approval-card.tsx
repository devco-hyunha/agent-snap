// 승인 카드 UI. kind에 따라 분기하여 표시한다. Esc는 거부로 회신하고 카드 안에서 포커스를 가둔다.
import { Button } from "@kobalte/core/button";
import { getLocale } from "../../constants/locale";
import type { ApprovalCardProps } from "../../types/tool-card.types";

export const ApprovalCard = (props: ApprovalCardProps) => {
  const t = getLocale();

  const handleKeyDown = (event: KeyboardEvent) => {
    if (event.key === "Escape") {
      event.preventDefault();
      props.card.onReject();
    }
  };

  return (
    <div
      class="rounded border border-yellow-500 bg-yellow-50 p-3"
      role="alertdialog"
      tabindex={-1}
      onKeyDown={handleKeyDown}
    >
      <p class="text-sm font-medium text-ink">{props.card.description}</p>
      <div class="mt-2 flex gap-2">
        <Button
          class="rounded border border-line bg-green-600 px-3 py-1 text-xs text-white"
          onClick={props.card.onApprove}
        >
          {t.BTN_APPROVE}
        </Button>
        <Button
          class="rounded border border-line bg-red-600 px-3 py-1 text-xs text-white"
          onClick={props.card.onReject}
        >
          {t.BTN_REJECT}
        </Button>
      </div>
    </div>
  );
};