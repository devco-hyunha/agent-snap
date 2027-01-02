// 설정 모달: API 키 관리 탭(마스킹 조회·쓰기 전용 원자 저장, 원문 비노출).
import { For, Show, createEffect, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import {
  deleteApiKey,
  fetchSettingsConfig,
  saveApiKey,
} from "../../services/settings-admin.ts";
import type { SettingsEndpointItem } from "../../services/types.ts";
import { useToast } from "../../state/toast/toast.ts";
import { Button } from "../common/button";

export const SettingsKeysTab = () => {
  const t = getLocale();
  const toast = useToast();
  const [endpoints, setEndpoints] = createSignal<readonly SettingsEndpointItem[]>([]);
  const [drafts, setDrafts] = createSignal<Record<string, string>>({});

  const reload = async () => {
    try {
      setEndpoints(await fetchSettingsConfig());
    } catch {
      setEndpoints([]);
    }
  };

  createEffect(() => {}, () => { void reload(); });

  const handleSave = async (endpoint: string) => {
    const val = (drafts()[endpoint] ?? "").trim();
    if (val.length === 0) return;
    try {
      await saveApiKey(endpoint, val);
      setDrafts((prev) => ({ ...prev, [endpoint]: "" }));
      toast.showInfo(t.SETTINGS_SAVED);
      await reload();
    } catch {
      toast.showError(t.SETTINGS_SAVE_FAILED);
    }
  };

  const handleDelete = async (endpoint: string) => {
    try {
      await deleteApiKey(endpoint);
      toast.showInfo(t.SETTINGS_SAVED);
      await reload();
    } catch {
      toast.showError(t.SETTINGS_SAVE_FAILED);
    }
  };

  return (
    <div class="flex max-h-72 flex-col gap-2 overflow-auto text-xs">
      <For each={endpoints()}>
        {(ep) => (
          <div class="rounded border border-line bg-surface-raised p-2">
            <div class="mb-1 flex items-center justify-between">
              <span class="font-medium text-ink">{ep.name}</span>
              <span class="font-mono text-[11px] text-ink-muted">
                {ep.has_key ? `${t.SETTINGS_KEY_REGISTERED} (${ep.key_masked ?? "****"})` : t.SETTINGS_KEY_UNSET}
              </span>
            </div>
            <div class="flex gap-1">
              <input
                type="password"
                autocomplete="off"
                placeholder={t.SETTINGS_KEY_PLACEHOLDER}
                value={drafts()[ep.name] ?? ""}
                class="flex-1 rounded border border-line bg-surface px-2 py-1 text-ink"
                onInput={(e) => setDrafts((prev) => ({ ...prev, [ep.name]: e.currentTarget.value }))}
              />
              <Button variant="primary" onClick={() => void handleSave(ep.name)}>
                {t.BTN_SAVE}
              </Button>
              <Show when={ep.has_key}>
                <Button variant="quiet" onClick={() => void handleDelete(ep.name)}>
                  {t.BTN_DELETE}
                </Button>
              </Show>
            </div>
          </div>
        )}
      </For>
    </div>
  );
};
