// 설정 store. 큐 깊이와 옵트인 설정을 관리한다.
import { createStore } from "solid-js";
import { fetchQueueDepth, saveQueueDepth } from "../../services/settings";
import { DEFAULT_QUEUE_DEPTH } from "../../constants/agent.constants";
import type { SettingsState, SettingsStore } from "../../types/settings.types";

export const createSettingsStore = (): SettingsStore => {
  const [state, setState] = createStore<SettingsState>({
    queueDepth: DEFAULT_QUEUE_DEPTH,
    voiceRefine: false,
    sleepPrevention: false,
  });

  const updateQueueDepth = async (depth: number) => {
    setState((s) => {
      s.queueDepth = depth;
    });
    await saveQueueDepth(depth);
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