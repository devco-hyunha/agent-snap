// 사이드 채팅 탭 타입. 메시지·응답·store 모양만 두고 로직은 두지 않음.

// 메시지 역할. 서버 정본과 동일하게 user·assistant만 쓴다.
export type SideRole = "user" | "assistant";

// 사이드 채팅 메시지 한 건.
export interface SideMessageView {
  role: SideRole;
  content: string;
  at: number;
}

// 서버 사이드 채팅 응답.
export interface SideChatResponse {
  messages: SideMessageView[];
}

// 사이드 채팅 탭 상태.
export interface SideChatState {
  messages: SideMessageView[];
  loading: boolean;
  sending: boolean;
}

// 사이드 채팅 store가 노출하는 면.
export interface SideChatStore {
  readonly state: SideChatState;
  refresh: (sessionId: string) => Promise<void>;
  send: (sessionId: string, text: string) => Promise<void>;
}

// 사이드 채팅 연동 계층 면. 시험에서 가짜 서비스를 주입할 수 있게 함수만 받는다.
export interface SideChatService {
  list: (sessionId: string) => Promise<SideChatResponse>;
  send: (sessionId: string, text: string) => Promise<SideChatResponse>;
}