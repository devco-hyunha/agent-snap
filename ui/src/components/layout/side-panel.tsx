// 우측 패널. 펼쳐질 때는 열을 채우고, 접힐 때는 접기 버튼만 그린다.
import { Show } from "@solidjs/web";
import { CollapsedRail } from "../common/collapsed-rail";
import { CollapseButton } from "../common/button";
import { getLocale } from "../../constants/locale";
import type { CollapseButtonProps } from "../common/button.types";

/**
 * 우측 패널을 그린다. 펼쳐진 상태에서는 제목·내용을, 접힌 상태에서는 접기 버튼 레일만 보여준다.
 *
 * @param props - 접기 상태와 토글 액션
 * @returns 우측 패널
 */
export const SidePanel = (props: CollapseButtonProps) => {
  const t = getLocale();
  return (
    <Show when={props.show} fallback={
      <aside class="flex h-full w-full flex-col gap-2 overflow-hidden border-l border-line p-3" aria-label={t.ARIA_PANEL}>
        <div class="flex items-center justify-between">
          <h2 class="text-sm font-semibold text-ink-soft">{t.TITLE_PANEL}</h2>
          <CollapseButton show={props.show} onToggle={props.onToggle} />
        </div>
        <p class="text-xs text-ink-muted">{t.PANEL_EMPTY}</p>
      </aside>
    }>
      <CollapsedRail show={props.show} onToggle={props.onToggle} />
    </Show>
  );
};