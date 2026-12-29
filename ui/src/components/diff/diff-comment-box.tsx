// diff 라인 인라인 코멘트 입력 상자. 초안 상태와 전송만 맡는다.
import { createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import { Button } from "../common/button";
import { isImeKeyEvent } from "../shortcuts/input/is-ime-event.ts";

/**
 * 코멘트 입력 상자를 그린다. 전송을 누르면 채운 본문만 콜백으로 내보낸다.
 *
 * @param props - 제출 콜백과 닫기 콜백
 * @returns 코멘트 입력 상자
 */
export const DiffCommentBox = (props: {
  onSubmit: (text: string) => Promise<void>;
  onClose: () => void;
}) => {
  const t = getLocale();
  const [draft, setDraft] = createSignal("");

  const submit = async (): Promise<void> => {
    await props.onSubmit(draft());
    setDraft("");
    props.onClose();
  };

  return (
    <div class="flex gap-1 p-1">
      <input
        class="min-w-0 flex-1 border border-line bg-surface px-1 text-[11px] text-ink"
        placeholder={t.DIFF_COMMENT_PLACEHOLDER}
        value={draft()}
        onInput={(e) => setDraft(e.currentTarget.value)}
        onKeyDown={(e) => { if (!isImeKeyEvent(e) && e.key === "Enter") void submit(); }}
      />
      <Button variant="ghost" class="text-[11px] no-underline" onClick={() => void submit()}>
        {t.BTN_SEND}
      </Button>
    </div>
  );
};