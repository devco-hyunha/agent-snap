// 설정 store. 큐 깊이와 옵트인 설정을 관리한다.
import { createStore } from "solid-js";
import { fetchQueueDepth, saveQueueDepth } from "../../services/settings";
import { DEFAULT_QUEUE_DEPTH } from "../../constants/agent.constants";
import { QUEUE_SAVE_DEBOUNCE_MS } from "../../constants/settings.constants";
import type { SettingsState, SettingsStore } from "../../types/settings.types";

export const createSettingsStore = (): SettingsStore => {
  const [state, setState] = createStore<SettingsState>({
    queueDepth: DEFAULT_QUEUE_DEPTH,
    voiceRefine: false,
    sleepPrevention: false,
  });
  let saveTimer: ReturnType<typeof setTimeout> | null = null;

  const updateQueueDepth = (depth: number) => {
    setState((s) => {
      s.queueDepth = depth;
    });
    if (saveTimer !== null) clearTimeout(saveTimer);
    // 한 번의 드래그는 저장을 한 번으로 모으고 가장 최신 값만 보냄.
    saveTimer = setTimeout(() => {
      saveTimer = null;
      void saveQueueDepth(state.queueDepth);
    }, QUEUE_SAVE_DEBOUNCE_MS);
  };

  const loadQueueDepth = async () => {
    const depth = await fetchQueueDepth();
    setState((s) => {
      s.queueDepth = depth;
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
  };

  return {
    get state() {
      return state;
    },
    updateQueueDepth,
    loadQueueDepth,
    toggleVoiceRefine,
    toggleSleepPrevention,
  };
};