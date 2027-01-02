// 슬래시 명령 실행 훅 콜백 타입 정본.

export interface SlashExecutorCallbacks {
  readonly onClearChat?: () => void;
  readonly onNewSession?: () => void;
  readonly onOpenDiff?: () => void;
  readonly onExportChat?: () => void;
  readonly onHistoryRefresh?: () => void;
}
