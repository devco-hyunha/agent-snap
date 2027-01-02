// 설정 모달: 영속 승인 패턴 조회·삭제 탭.
import { For, Show, createEffect, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import {
  deleteApprovalPattern,
  fetchApprovalPatterns,
} from "../../services/approval-patterns.ts";
import { useToast } from "../../state/toast/toast.ts";
import { Button } from "../common/button";

export const SettingsPatternsTab = () => {
  const t = getLocale();
  const toast = useToast();
  const [patterns, setPatterns] = createSignal<readonly string[]>([]);

  const reload = async () => {
    try {
      setPatterns(await fetchApprovalPatterns());
    } catch {
      setPatterns([]);
    }
  };

  createEffect(() => {}, () => { void reload(); });

  const handleDelete = async (index: number) => {
    try {
      setPatterns(await deleteApprovalPattern(index));
      toast.showInfo(t.SETTINGS_SAVED);
    } catch {
      toast.showError(t.SETTINGS_SAVE_FAILED);
    }
  };

  return (
    <div class="flex max-h-72 flex-col gap-1.5 overflow-auto text-xs">
      <Show
        when={patterns().length > 0}
        fallback={<p class="text-ink-muted">{t.APPROVAL_PATTERNS_EMPTY}</p>}
      >
        <For each={patterns()}>
          {(pattern, idx) => (
            <div class="flex items-center justify-between rounded border border-line bg-surface-raised px-2 py-1">
              <span class="truncate font-mono text-ink">{pattern}</span>
              <Button variant="quiet" onClick={() => void handleDelete(idx())}>
                {t.BTN_DELETE}
              </Button>
            </div>
          )}
        </For>
      </Show>
    </div>
  );
};
