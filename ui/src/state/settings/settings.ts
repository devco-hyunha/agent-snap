// 설정 store. 큐 깊이·도구 그룹 토글·감시 모드·옵트인 설정 관리.
import { createStore } from "solid-js";
import { fetchServerSettings, saveServerSettings } from "../../services/settings";
import { DEFAULT_QUEUE_DEPTH } from "../../constants/agent.constants";
import { QUEUE_SAVE_DEBOUNCE_MS } from "../../constants/settings.constants";
import type { MonitorMode, SettingsState, SettingsStore } from "../../types/settings.types";

export const createSettingsStore = (): SettingsStore => {
  const [state, setState] = createStore<SettingsState>({
    queueDepth: DEFAULT_QUEUE_DEPTH,
    voiceRefine: false,
    sleepPrevention: false,
    sleepPreventSupported: true,
    enableSymbolTools: false,
    enableWebTools: false,
    enableExecuteTool: false,
    monitorMode: "off",
  });
  let saveTimer: ReturnType<typeof setTimeout> | null = null;

  const persist = () => {
    void saveServerSettings({
      queue_depth: state.queueDepth,
      enable_symbol_tools: state.enableSymbolTools,
      enable_web_tools: state.enableWebTools,
      enable_execute_tool: state.enableExecuteTool,
      monitor_mode: state.monitorMode,
      prevent_sleep: state.sleepPrevention,
    });
  };

  const updateQueueDepth = (depth: number) => {
    setState((s) => {
      s.queueDepth = depth;
    });
    if (saveTimer !== null) clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      saveTimer = null;
      persist();
    }, QUEUE_SAVE_DEBOUNCE_MS);
  };

  const loadQueueDepth = async () => {
    const data = await fetchServerSettings();
    setState((s) => {
      s.queueDepth = data.queue_depth;
      if (typeof data.enable_symbol_tools === "boolean") {
        s.enableSymbolTools = data.enable_symbol_tools;
      }
      if (typeof data.enable_web_tools === "boolean") {
        s.enableWebTools = data.enable_web_tools;
      }
      if (typeof data.enable_execute_tool === "boolean") {
        s.enableExecuteTool = data.enable_execute_tool;
      }
      if (data.monitor_mode) {
        s.monitorMode = data.monitor_mode;
      }
      if (typeof data.prevent_sleep === "boolean") {
        s.sleepPrevention = data.prevent_sleep;
      }
      if (typeof data.sleep_prevent_supported === "boolean") {
        s.sleepPreventSupported = data.sleep_prevent_supported;
      }
    });
  };

  const toggleVoiceRefine = () => {
    setState((s) => {
      s.voiceRefine = !s.voiceRefine;
    });
  };

  const toggleSleepPrevention = () => {
    setState((s) => {
      s.sleepPrevention = !s.sleepPrevention;
    });
    persist();
  };

  const toggleSymbolTools = () => {
    setState((s) => {
      s.enableSymbolTools = !s.enableSymbolTools;
    });
    persist();
  };

  const toggleWebTools = () => {
    setState((s) => {
      s.enableWebTools = !s.enableWebTools;
    });
    persist();
  };

  const toggleExecuteTool = () => {
    setState((s) => {
      s.enableExecuteTool = !s.enableExecuteTool;
    });
    persist();
  };

  const setMonitorMode = (mode: MonitorMode) => {
    setState((s) => {
      s.monitorMode = mode;
    });
    persist();
  };

  return {
    get state() {
      return state;
    },
    updateQueueDepth,
    loadQueueDepth,
    toggleVoiceRefine,
    toggleSleepPrevention,
    toggleSymbolTools,
    toggleWebTools,
    toggleExecuteTool,
    setMonitorMode,
  };
};
