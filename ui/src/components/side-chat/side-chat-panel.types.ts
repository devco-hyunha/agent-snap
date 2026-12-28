// 사이드 채팅 패널이 받는 props. 현재 세션 지목 함수만 받는다.
export interface SideChatPanelProps {
  getSessionId: () => string;
}