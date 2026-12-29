// 모달 접근성 순수 로직. Esc 닫기 판별과 닫힘 후 트리거 포커스 복귀 계산.

/** 모달에서 Escape 키 입력 시 닫아야 하는지 판별. IME 조합 중은 무시. */
export const shouldCloseModalOnKey = (key: string, isComposing: boolean): boolean =>
  !isComposing && key === "Escape";

/** 이전 포커스 요소가 여전히 DOM에 연결되어 복귀 가능한지 확인. */
export const canRestoreFocus = (el: { isConnected?: boolean; focus?: unknown } | null): boolean =>
  el !== null && el.isConnected !== false && typeof el.focus === "function";

/** 이전 포커스 요소가 유효하면 포커스를 복귀하고 성공 여부를 반환. */
export const restoreFocusTo = (
  el: { isConnected?: boolean; focus?: () => void } | null,
): boolean => {
  if (!canRestoreFocus(el)) return false;
  el!.focus!();
  return true;
};
