// 프롬프트 정본 타입. 상태기계·전송 계층·입력 뷰가 함께 씀.
import type { ChatRow } from "./stream.types";

/** 입력 상태기계 단계(OpenCode 패턴 7). 비어 있음·작성·전송 중. */
export type PromptPhase = "empty" | "draft" | "sending";

/** 승인 결정 값 4지(한 번·세션·패턴·거부). */
export type ApprovalDecision = "allow" | "allow_session" | "allow_pattern" | "deny";

/** 재전송할 수 있는 실패한 턴. 원문과 첨부를 그대로 담아 다시 보냄. */
export interface FailedTurn {
  /** 실패한 턴의 원문. */
  text: string;
  /** 실패한 턴에 실려 있던 첨부 목록. */
  attachments: PromptAttachment[];
}

/** 서버 `ContextItem` 7종 계약 정본. */
export type ContextItemPayload =
  | { readonly type: "folder"; readonly path: string }
  | { readonly type: "diff"; readonly path?: string }
  | { readonly type: "symbol"; readonly query: string; readonly path?: string }
  | { readonly type: "terminal"; readonly snapshot?: string; readonly tail_lines?: number }
  | { readonly type: "url"; readonly url: string }
  | { readonly type: "rules"; readonly path?: string }
  | { readonly type: "session"; readonly session_id: string; readonly project?: string };

/** 입력창 칩 표시용 다종 컨텍스트 항목. */
export interface PromptContextItemChip {
  readonly id: string;
  readonly label: string;
  readonly payload: ContextItemPayload;
}

/** 입력 상태기계 전체. 초안 문장·첨부 목록·거부 이유·단계를 한곳에서 관리. */
export interface PromptState {
  /** 입력 중인 초안 문장. */
  text: string;
  /** 붙인 첨부 목록. 큐 요청에는 실지 않음. */
  attachments: PromptAttachment[];
  /** 프롬프트에 본문을 함께 주입할 작업 폴더 파일 상대 경로 목록. */
  contextFiles: string[];
  /** 프롬프트에 함께 주입할 다종 `@` 컨텍스트 항목 목록. */
  contextItems: PromptContextItemChip[];
  /** 큐에 대기 중인 지시 원문 목록. */
  queuedMessages: string[];
  /** 직전 첨부가 거부된 이유 키 목록. 뷰가 문구로 표시. */
  rejections: PromptAttachmentReject[];
  /** 현재 단계. 전송 중에는 버튼·Enter를 억제. */
  phase: PromptPhase;
  /** 실행 중 여부. 실행 중이면 전송이 큐로 간다. */
  isRunning: boolean;
  /** 큐에 쌓인 개수. 0이면 표시 안 함. */
  queueCount: number;
  /** 재시도 가능한 직전 실패 턴. 없으면 없음. */
  lastFailed: FailedTurn | null;
  /** 선택된 모델 이름(빈 문자열이면 서버 기본 모델). */
  selectedModel?: string;
  /** 계획 모드 활성 여부(true면 쓰기·명령 도구 차단). */
  planMode?: boolean;
}

/** 서버 첨부 계약 한 칸. base64는 인코딩된 이미지 바이트. */
export interface PromptAttachment {
  /** 원본 파일 이름. 칩 표시 재료. */
  name: string;
  /** 서버 정본 `AttachmentBody`의 `media_type` 열쇠와 같은 모양. 매직바이트 판별 매체 이름(png·jpeg·gif·webp). */
  media_type: string;
  /** base64로 인코딩한 이미지 바이트. */
  data: string;
}

/** 정본이 없는 파일(드롭·붙여넣기)에 붙이는 칩 표시 이름과 원본 바이트. */
export interface PromptAttachmentItem {
  /** 파일 객체에서 뽑은 이름. 없으면 붙여넣기 기본 이름. */
  name: string;
  /** 파일 원본 바이트. 매직바이트·상한 검증에 씀. */
  bytes: Uint8Array;
}

/** 첨부 거부 이유 로케일 키. 정본은 로케일 문구 파일. */
export type PromptAttachmentReject =
  | "ATTACH_REJECT_UNSUPPORTED"
  | "ATTACH_REJECT_OVER_LIMIT";

/** 입력 뷰가 store에서 읽는 값과 부르는 동작. */
export interface PromptStore {
  readonly state: PromptState;
  setText: (text: string) => void;
  addFiles: (files: PromptAttachmentItem[]) => void;
  removeAttachment: (index: number) => void;
  addContextFile: (path: string) => void;
  removeContextFile: (path: string) => void;
  addContextItem: (chip: PromptContextItemChip) => void;
  removeContextItem: (id: string) => void;
  submit: () => Promise<void>;
  /** 실행 중 멈춤 요청. POST /sessions/{id}/interrupt. */
  interrupt: () => Promise<void>;
  /** 큐 개수 갱신. 스트림에서 message_queued·rejected 수신 시 부름. */
  updateQueueCount: (count: number) => void;
  /** 큐 마지막 항목 수정. PUT /sessions/{id}/queue/{index}. */
  updateQueuedMessage: (message: string) => Promise<void>;
  /** 지정 인덱스의 큐 항목 수정. */
  updateQueuedMessageAt: (index: number, message: string) => Promise<void>;
  /** 큐 마지막 항목 취소. DELETE /sessions/{id}/queue/{index}. */
  cancelQueuedMessage: () => Promise<void>;
  /** 지정 인덱스의 큐 항목 취소. */
  cancelQueuedMessageAt: (index: number) => Promise<void>;
  /** 큐에 쌓인 지시를 즉시 전달함. POST /sessions/{id}/queue/flush. */
  flushQueue: () => Promise<void>;
  /** 입력 초안만 비우는 로컬 동작. 서버 큐 취소는 cancelQueuedMessage. */
  clearQueuedText: () => void;
  /** 직전 실패 턴의 원문과 첨부를 그대로 재전송함. */
  retryFailedTurn: () => Promise<void>;
  /** 승인·거부 회신. POST /approval/{key}/decision(열쇠로 회신, 거부 메모 선택). */
  replyApproval: (key: string, decision: ApprovalDecision, note?: string) => Promise<void>;
  /** 스트림 이벤트 하나를 실행 상태·큐 개수에 반영함. */
  applyStreamEvent: (event: ChatRow["kind"]) => void;
  /** 세션 전환 시 실행 상태와 큐 개수를 초기화함. */
  resetRunState: () => void;
  /** 턴 실행에 쓸 모델 이름을 지정한다(빈 문자열이면 기본 모델). */
  setModel: (model: string) => void;
  /** Build/Plan 모드를 전환함. */
  togglePlanMode: () => void;
}

/** 프롬프트 store가 밖에서 받는 환경. send는 연동 계층 함수만 주입. */
export interface PromptContext {
  sessionId: () => string;
  send: (path: string, body: unknown) => Promise<void>;
  sendPut: (path: string, body: unknown) => Promise<void>;
  sendDelete: (path: string) => Promise<void>;
  /** 전송 직후 낙관적 사용자 메시지를 대화 스토어에 즉시 올리는 콜백. */
  onOptimisticUser?: (
    clientId: string,
    text: string,
    attachmentCount: number,
    images?: readonly { name: string; mediaType: string; data: string }[],
  ) => void;
  /** 전송 실패 시 낙관적 사용자 메시지를 실패 상태로 표시하는 콜백. */
  onOptimisticFailed?: (clientId: string) => void;
  /** 전송 수락 직후 대기 타이머를 건너뛰고 스트림을 즉시 당겨오는 콜백. */
  nudgeStream?: () => void;
  /** 메시지 전송 후 스트림 재연결을 위해 호출되는 함수(하위 호환). */
  reconnectStream?: () => void;
}