// 접기·열기 공통 버튼. 세션 목록과 패널이 함께 쓴다.
import { Button } from "./button";
import { getLocale } from "../../constants/locale";
import type { CollapseButtonProps } from "./button.types";

export const CollapseButton = (props: CollapseButtonProps) => {
  const t = getLocale();
  return (
    <Button
      variant="quiet"
      class={props.class}
      ariaLabel={props.show ? t.BTN_TOGGLE_OPEN : t.BTN_TOGGLE_CLOSE}
      onClick={props.onToggle}
    >
      {props.show ? t.BTN_TOGGLE_OPEN : t.BTN_TOGGLE_CLOSE}
    </Button>
  );
};