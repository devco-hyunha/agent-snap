// 슬래시 명령 실실행 훅(/compact·/plan·/build·/models·/clear·/help)
import { getLocale } from "../../constants/locale";
import { compactSession } from "../../services/compact.ts";
import { fetchModels } from "../../services/models.ts";
import { useToast } from "../../state/toast/toast.ts";
import type { PromptStore } from "../../types/prompt.types";

export const useSlashExecutor = (
  store: PromptStore,
  getSessionId: () => string,
  onClearChat?: () => void,
) => {
  const t = getLocale();
  const toast = useToast();

  const execute = (raw: string): boolean => {
    const cmd = raw.trim().split(/\s+/)[0]?.toLowerCase() ?? "";
    if (!cmd.startsWith("/")) return false;
    if (cmd === "/plan") {
      if (!store.state.planMode) store.togglePlanMode();
      store.setText("");
      return true;
    }
    if (cmd === "/build") {
      if (store.state.planMode) store.togglePlanMode();
      store.setText("");
      return true;
    }
    if (cmd === "/clear") {
      store.setText("");
      onClearChat?.();
      toast.showInfo(t.SLASH_CLEARED);
      return true;
    }
    if (cmd === "/help") {
      store.setText("");
      toast.showInfo(t.SLASH_HELP_TEXT);
      return true;
    }
    if (cmd === "/models") {
      store.setText("");
      void fetchModels()
        .then((list) => {
          const names = list.map((m) => m.name).join(", ") || "-";
          toast.showInfo(`${t.SLASH_MODELS_HEADER}: ${names}`);
        })
        .catch(() => {});
      return true;
    }
    if (cmd === "/compact") {
      store.setText("");
      const sid = getSessionId();
      if (sid.length === 0) return true;
      void compactSession(sid)
        .then((res) => toast.showInfo(res.notices[0] || t.SLASH_COMPACT_DONE))
        .catch(() => toast.showError(t.SLASH_COMPACT_FAILED));
      return true;
    }
    return false;
  };

  return { execute };
};
