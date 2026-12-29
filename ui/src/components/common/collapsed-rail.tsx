// 접힌 열 레일. 접기 버튼 하나만 세로 중앙에 담아 보여주는 최소 스트립.
import { CollapseButton } from "./collapse-button";
import type { CollapseButtonProps } from "./button.types";

/**
 * 접힌 열 레일을 그린다. 접기 버튼 하나만 세로 중앙에 놓는다.
 *
 * @param props - 접기 버튼과 동일한 props
 * @returns 접힌 열 레일
 */
export const CollapsedRail = (props: CollapseButtonProps) => (
  <div class="flex h-full w-full items-center justify-center border-line p-1">
    <CollapseButton show={props.show} onToggle={props.onToggle} />
  </div>
);