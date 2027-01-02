// 설정 모달: 모델·엔드포인트 관리 탭.
import { For, createEffect, createSignal } from "solid-js";
import { getLocale } from "../../constants/locale";
import {
  addEndpointConfig,
  addModelConfig,
  deleteEndpointConfig,
  deleteModelConfig,
  fetchSettingsConfig,
} from "../../services/settings-admin.ts";
import type { SettingsEndpointItem } from "../../services/types.ts";
import { useToast } from "../../state/toast/toast.ts";
import { Button } from "../common/button";

export const SettingsModelsTab = () => {
  const t = getLocale();
  const toast = useToast();
  const [endpoints, setEndpoints] = createSignal<readonly SettingsEndpointItem[]>([]);
  const [epName, setEpName] = createSignal("");
  const [epKind, setEpKind] = createSignal("openai");
  const [epUrl, setEpUrl] = createSignal("");
  const [modelEp, setModelEp] = createSignal("");
  const [modelName, setModelName] = createSignal("");
  const [modelId, setModelId] = createSignal("");

  const reload = async () => {
    try {
      const list = await fetchSettingsConfig();
      setEndpoints(list);
      if (modelEp().length === 0 && list.length > 0) setModelEp(list[0].name);
    } catch {
      setEndpoints([]);
    }
  };

  createEffect(() => {}, () => { void reload(); });

  const handleAddEndpoint = async () => {
    if (epName().trim() === "" || epUrl().trim() === "") return;
    try {
      await addEndpointConfig(epName().trim(), epKind(), epUrl().trim());
      setEpName(""); setEpUrl("");
      toast.showInfo(t.SETTINGS_SAVED);
      await reload();
    } catch {
      toast.showError(t.SETTINGS_SAVE_FAILED);
    }
  };

  const handleAddModel = async () => {
    if (modelEp().trim() === "" || modelName().trim() === "" || modelId().trim() === "") return;
    try {
      await addModelConfig(modelEp().trim(), modelName().trim(), modelId().trim());
      setModelName(""); setModelId("");
      toast.showInfo(t.SETTINGS_SAVED);
      await reload();
    } catch {
      toast.showError(t.SETTINGS_SAVE_FAILED);
    }
  };

  return (
    <div class="flex flex-col gap-3 text-xs">
      <div class="flex flex-col gap-1.5 rounded border border-line p-2">
        <p class="font-medium text-ink-soft">{t.SETTINGS_ADD_ENDPOINT}</p>
        <div class="flex gap-1">
          <input class="w-24 rounded border border-line bg-surface px-1.5 py-1 text-ink" placeholder={t.SETTINGS_ENDPOINT_NAME_PH} value={epName()} onInput={(e) => setEpName(e.currentTarget.value)} />
          <select class="rounded border border-line bg-surface px-1.5 py-1 text-ink" value={epKind()} onChange={(e) => setEpKind(e.currentTarget.value)}>
            <option value="openai">openai</option>
            <option value="openrouter">openrouter</option>
            <option value="ollama">ollama</option>
            <option value="lmstudio">lmstudio</option>
            <option value="llamacpp">llamacpp</option>
            <option value="vllm">vllm</option>
          </select>
          <input class="flex-1 rounded border border-line bg-surface px-1.5 py-1 text-ink" placeholder={t.SETTINGS_BASE_URL_PH} value={epUrl()} onInput={(e) => setEpUrl(e.currentTarget.value)} />
          <Button variant="primary" onClick={() => void handleAddEndpoint()}>{t.BTN_ADD}</Button>
        </div>
      </div>

      <div class="flex flex-col gap-1.5 rounded border border-line p-2">
        <p class="font-medium text-ink-soft">{t.SETTINGS_ADD_MODEL}</p>
        <div class="flex gap-1">
          <input class="w-24 rounded border border-line bg-surface px-1.5 py-1 text-ink" placeholder={t.SETTINGS_ENDPOINT_NAME_PH} value={modelEp()} onInput={(e) => setModelEp(e.currentTarget.value)} />
          <input class="w-28 rounded border border-line bg-surface px-1.5 py-1 text-ink" placeholder={t.SETTINGS_MODEL_NAME_PH} value={modelName()} onInput={(e) => setModelName(e.currentTarget.value)} />
          <input class="flex-1 rounded border border-line bg-surface px-1.5 py-1 text-ink" placeholder={t.SETTINGS_MODEL_ID_PH} value={modelId()} onInput={(e) => setModelId(e.currentTarget.value)} />
          <Button variant="primary" onClick={() => void handleAddModel()}>{t.BTN_ADD}</Button>
        </div>
      </div>

      <div class="flex max-h-56 flex-col gap-2 overflow-auto">
        <For each={endpoints()}>
          {(ep) => (
            <div class="rounded border border-line bg-surface-raised p-2">
              <div class="flex items-center justify-between">
                <span class="font-medium text-ink">{ep.name} ({ep.kind})</span>
                <Button variant="quiet" onClick={() => void deleteEndpointConfig(ep.name).then(reload)}>
                  {t.BTN_DELETE}
                </Button>
              </div>
              <p class="truncate font-mono text-[11px] text-ink-muted">{ep.base_url}</p>
              <ul class="mt-1 flex flex-col gap-0.5">
                <For each={ep.models}>
                  {(m) => (
                    <li class="flex items-center justify-between font-mono text-[11px] text-ink">
                      <span>{m.name} → {m.id}</span>
                      <Button variant="quiet" onClick={() => void deleteModelConfig(ep.name, m.name).then(reload)}>
                        {t.BTN_DELETE}
                      </Button>
                    </li>
                  )}
                </For>
              </ul>
            </div>
          )}
        </For>
      </div>
    </div>
  );
};
