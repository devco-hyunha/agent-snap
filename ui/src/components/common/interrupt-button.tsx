// interrupt 버튼. 실행 중일 때 멈춤을 요청한다.
import { Button } from "./button";
import { getLocale } from "../../constants/locale";
import type { InterruptButtonProps } from "../../types/interrupt-button.types";

export const InterruptButton = (props: InterruptButtonProps) => {
  const t = getLocale();
  return (
    <Button
      variant="primary"
      disabled={props.disabled ?? false}
      ariaLabel={t.BTN_INTERRUPT}
      onClick={props.onInterrupt}
    >
      {t.BTN_INTERRUPT}
    </Button>
  );
};