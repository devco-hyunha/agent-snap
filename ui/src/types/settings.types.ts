// 설정 타입.
export type MonitorMode = "off" | "detect_only" | "correct";
export type SettingsTab = "general" | "models" | "keys" | "rules" | "patterns" | "shortcuts";

export interface SettingsState {
  queueDepth: number;
  voiceRefine: boolean;
  sleepPrevention: boolean;
  sleepPreventSupported: boolean;
  enableSymbolTools: boolean;
  enableWebTools: boolean;
  enableExecuteTool: boolean;
  monitorMode: MonitorMode;
}

export interface SettingsStore {
  readonly state: SettingsState;
  updateQueueDepth: (depth: number) => void;
  loadQueueDepth: () => Promise<void>;
  toggleVoiceRefine: () => void;
  toggleSleepPrevention: () => void;
  toggleSymbolTools: () => void;
  toggleWebTools: () => void;
  toggleExecuteTool: () => void;
  setMonitorMode: (mode: MonitorMode) => void;
}
