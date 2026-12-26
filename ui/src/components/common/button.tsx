// 접기·열기 공통 버튼.
import { Button } from "@kobalte/core/button";
import { getLocale } from "../../constants/locale";
import type { CollapseButtonProps } from "./button.types";

export const CollapseButton = (props: CollapseButtonProps) => {
  const t = getLocale();
  return (
    <Button
      class={`rounded px-1 text-xs text-ink-muted ${props.class ?? ""}`}
      aria-label={props.show ? t.BTN_TOGGLE_OPEN : t.BTN_TOGGLE_CLOSE}
      onClick={props.onToggle}
    >
      {props.show ? t.BTN_TOGGLE_OPEN : t.BTN_TOGGLE_CLOSE}
    </Button>
  );
};