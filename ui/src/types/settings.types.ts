// 설정 타입.
export interface SettingsState {
  queueDepth: number;
  voiceRefine: boolean;
  sleepPrevention: boolean;
}

export interface SettingsStore {
  readonly state: SettingsState;
  updateQueueDepth: (depth: number) => Promise<void>;
  loadQueueDepth: () => Promise<void>;
  toggleVoiceRefine: () => void;
  toggleSleepPrevention: () => void;
}