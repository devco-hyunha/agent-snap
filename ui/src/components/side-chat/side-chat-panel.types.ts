// 사이드 채팅 패널 props 정본.

export interface SideChatPanelProps {
  getSessionId: () => string;
  onPromoteToMain?: (text: string) => void;
}
