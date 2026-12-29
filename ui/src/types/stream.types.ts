// 스트림 관련 타입. SSE 이벤트, 대화 행, 연결 상태, store 면을 한곳에 모음.
export type StreamEventName =
  | "user_message"
  | "reasoning_text"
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
  /** 카드 재료(승인 열쇠·도구 대상·실행 상태). 페이로드에서 분리해 실음. */
  readonly meta?: RowMeta;
}

/** 대화 행에 실리는 카드 재료. 문자열 파싱 대신 정본 필드로 전달함. */
export interface RowMeta {
  readonly target?: string;
  readonly status?: "loading" | "completed" | "error";
  readonly approvalKey?: string;
  /** 승인 카드 결정 상태. 결정 통보를 받으면 pending에서 바뀐다. */
  readonly approvalState?: "pending" | "approved" | "denied";
  /** 낙관적 사용자 메시지 대조용 식별자. 서버 echo 수신 시 치환에 씀. */
  readonly clientId?: string;
  /** 사용자 메시지에 붙은 첨부 개수. */
  readonly attachmentCount?: number;
  /** 낙관적 전송 대기 중 여부. */
  readonly pending?: boolean;
  /** 전송 실패 여부. */
  readonly failed?: boolean;
  /** 저장된 세션 이력에서 복원한 행 여부. */
  readonly fromHistory?: boolean;
  /** 감시 이벤트 범주 식별자. */
  readonly category?: string;
  /** 감시 이벤트 판정 규칙 식별자. */
  readonly rule?: string;
  /** 도구 이름(단일 카드 병합 키). */
  readonly toolName?: string;
  /** 도구 호출 결과 요약 텍스트. */
  readonly resultText?: string;
  /** 쓰기·편집 도구의 인라인 diff 텍스트(선택). */
  readonly diff?: string;
  /** 도구 호출 식별자(call_id). */
  readonly callId?: string;
  /** 도구 실행 소요 시간(ms). */
  readonly durationMs?: number;
  /** 1-based 턴 번호(분기·타임라인 기준). */
  readonly turnIndex?: number;
  /** 메시지 생성 시각(UNIX 초). */
  readonly timestamp?: number;
  /** 사용자 메시지 첨부 이미지 미리보기 목록. */
  readonly images?: readonly { name: string; mediaType: string; data: string }[];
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