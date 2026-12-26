// interrupt 버튼. 실행 중일 때 멈춤을 요청한다.
import { Button } from "@kobalte/core/button";
import { getLocale } from "../../constants/locale";
import type { InterruptButtonProps } from "../../types/interrupt-button.types";

export const InterruptButton = (props: InterruptButtonProps) => {
  const t = getLocale();
  return (
    <Button
      class="rounded border border-line px-3 py-2 text-sm text-ink disabled:opacity-50"
      disabled={props.disabled ?? false}
      aria-label={t.BTN_INTERRUPT}
      onClick={props.onInterrupt}
    >
      {t.BTN_INTERRUPT}
    </Button>
  );
};