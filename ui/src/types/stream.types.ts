// 스트림 관련 타입. SSE 이벤트, 대화 행, 연결 상태, store 면을 한곳에 모음.
export type StreamEventName =
  | "assistant_text"
  | "tool_call"
  | "tool_result"
  | "approval_request"
  | "turn_interrupted"
  | "message_queued"
  | "message_rejected"
  | "monitor_detected"
  | "session_end";

export interface RawEvent {
  event: string;
  id: string;
  data: string;
}

export type EventPayload = Record<string, unknown>;

export interface ChatRow {
  readonly after: number;
  readonly kind: StreamEventName | "system";
  readonly text: string;
  /** 카드 재료(승인 열쇠·도구 대상·실행 상태). 페이로드에서 분리해 싣는다. */
  readonly meta?: RowMeta;
}

/** 대화 행에 실리는 카드 재료. 문자열 파싱 대신 정본 필드로 전달한다. */
export interface RowMeta {
  readonly target?: string;
  readonly status?: "loading" | "completed" | "error";
  readonly approvalKey?: string;
  /** 승인 카드 결정 상태. 결정 통보를 받으면 pending에서 바뀐다. */
  readonly approvalState?: "pending" | "approved" | "denied";
}

export interface StreamState {
  rows: ChatRow[];
  lastAfter: number;
  retryAfterMs: number;
  connected: boolean;
}

export interface StreamStore {
  readonly state: StreamState;
  open: (sessionId: string) => void;
  close: () => void;
}