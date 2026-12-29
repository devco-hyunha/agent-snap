// SSE 이벤트·헤더·필드 이름 상수. 서버 live_contract.rs와 같은 문자열.
export const EVENT_USER_MESSAGE = "user_message" as const;
export const EVENT_REASONING_TEXT = "reasoning_text" as const;
export const EVENT_ASSISTANT_TEXT = "assistant_text" as const;
export const EVENT_TOOL_CALL = "tool_call" as const;
export const EVENT_TOOL_RESULT = "tool_result" as const;
export const EVENT_APPROVAL_REQUEST = "approval_request" as const;
export const EVENT_APPROVAL_DECISION = "decision" as const;
export const EVENT_TURN_INTERRUPTED = "turn_interrupted" as const;
export const EVENT_MESSAGE_QUEUED = "message_queued" as const;
export const EVENT_MESSAGE_REJECTED = "message_rejected" as const;
export const EVENT_MONITOR_DETECTED = "monitor_detected" as const;
export const EVENT_SESSION_END = "session_end" as const;

export const AFTER_FIELD = "after";
export const SESSION_FIELD = "session_id";
export const LAST_EVENT_ID_HEADER = "last-event-id";
export const RETRY_HEADER = "retry";

export const DEFAULT_RETRY_MS = 3000;
export const POLL_ACTIVE_MS = 300;
export const MAX_RETRY_MS = 30000;