# 06-rich-ux (08): 세부 명세 (Spec)

- 상위 문서: [plan.md](plan.md)
- 기준일: 2026-12-28 (`stability-fix` 병합 이후 실코드 기준)

## 1. 디자인 토큰 (`ui/src/assets/styles/styles.css`)

- 기존 5종(`--color-surface`, `--color-ink`, `--color-ink-muted`, `--color-ink-soft`, `--color-line`)을 유지하고 의미를 확장한다.
- 추가 계층(안):
  - 표면 계층: `--color-surface-raised`, `--color-surface-overlay`, `--color-surface-code`, `--color-surface-user`
  - 상태색: `--color-accent`, `--color-success`, `--color-warning`, `--color-danger`, `--color-info`
  - 경계·반경: `--color-line-strong`, `--radius-card`, `--radius-control`
- 컴포넌트 안 원시 hex 색상(`#...`) 및 임의 팔레트 하드코딩(`bg-blue-600`, `text-red-600`, `bg-amber-500/20`)을 토큰 유틸 클래스로 교체한다.

## 2. 대화 기본 흐름 (사용자 메시지 · 즉시 전송 · 스트리밍 · 이력 복원)

- **서버 `LiveEvent::UserMessage`**:
  - `crates/snap-core/src/server/stream/live_contract.rs`에 `UserMessage { text: String, client_id: Option<String>, attachment_count: usize }` 추가(이벤트 이름 `user_message`).
  - `turn_run.rs`는 턴 시작 직후(모델 호출 전) `UserMessage`를 라이브 보드에 발행한다(중간 지시 큐에서 합쳐진 지시는 필요 시 구분 표기).
- **즉시 비블로킹 전송**:
  - 전송(`submit()`) 시 네트워크 응답을 기다리지 않고 즉시:
    1. 입력창 텍스트·첨부를 비운다.
    2. 낙관적 사용자 행(`kind: "user_message"`, 임시 `client_id`, 첨부 미리보기 포함)을 채팅 스토어에 추가한다.
    3. `isRunning = true`로 전환해 응답 대기 상태 표시(예: "생각 중..." / 스켈레톤 펄스)와 중단(`Interrupt`) 버튼을 즉시 활성화한다.
  - 이미 열려 있는 세션 SSE 스트림을 그대로 유지하고, 전송 완료 후 `reconnectStream()`으로 행을 날리지 않는다.
  - 서버 `user_message` 이벤트가 도착하면 동일 `client_id`의 낙관적 행을 서버 커서(`after`)가 부여된 확정 행으로 치환해 중복을 방지한다.
  - 전송 실패 시 낙관적 행에 오류 배지·재시도 버튼을 표시하고 입력 원문을 복구 가능하게 남긴다.
  - 큐 메시지(`message_queued`)도 실행 중 보낸 내 메시지가 흐름에 보이도록 표시한다.
- **역할별 시각 구분**:
  - `user`: 우측/구분 배경 카드(`--color-surface-user`), 첨부 썸네일, 복사 버튼, 시각(선택).
  - `assistant`: 좌측 전체 폭, 마크다운/코드블록(T3), 복사 버튼.
  - `system` / `monitor_detected`: 컴팩트 중앙/인라인 배지.
- **세션 이력 복원**:
  - 기존 세션을 선택하거나 새로고침하면 `POST /session/{id}/continue`(또는 기존 이력 조회 경로)에서 저장된 `turns`(`input`/`output`)를 받아 `user_message` → `assistant_text` 순서의 행으로 채팅 창을 채운다.
  - 이후 라이브 보드에서 들어오는 실시간 이벤트는 중복 없이 뒤에 이어 붙인다(실행 중이 아닌 턴은 이미 저장된 이력으로 보임).
- **서버 턴 응답 방식**:
  - 기존 `POST /sessions/{id}/turn`의 동기 완료 계약을 깨지 않고 유지할지, 별도 비동기 수락(`202 Accepted` + 백그라운드 `tokio::spawn`)을 둘지는 승인 시 결정한다.

## 3. 리치 대화 렌더

- **마크다운/코드블록**: 제목·목록·표·인라인 코드·펜스 코드블록·링크(`http:`/`https:`만 허용, `javascript:` 차단)·인용구를 안전하게 렌더링한다. 코드블록은 언어 라벨·복사 버튼·긴 블록 접기/펼치기를 제공한다.
- **Thinking/Reasoning 블록**:
  - 서버 계약: `LiveEvent::ReasoningText { text: String }` 추가(`live_contract.rs`, 이벤트 이름 `reasoning_text`).
  - UI 표시: 기본 접힘 상태(토글 시 펼침), 스트리밍 중 진행 표시.
- **감시·교정 배지**: `monitor_detected` 이벤트를 범주(`category`)·규칙(`rule`) 배지 한 줄과 툴팁/접기 설명으로 표시한다.

## 4. 도구 카드 병합 · 인라인 Diff · 승인 4지

- **도구 카드 병합**:
  - `LiveEvent::ToolCall` / `ToolResult`에 선택 필드(`call_id`, `target`, `status`, `summary`, `diff`)를 하위 호환으로 추가한다.
  - 동일 `call_id`(없으면 직전 미완료 동일 도구명)의 `ToolCall`과 `ToolResult`를 한 카드로 갱신해 `loading → completed/error`를 보여 준다.
  - `diff` 요약이 있는 쓰기/편집 도구는 카드 안 접이식 인라인 Diff(`+`/`-` 강조)를 제공한다.
- **승인 4지**:
  - 선택지: 한 번 허용(`allow`) · 세션 허용(`allow_session`) · 패턴 저장(`allow_pattern`) · 지시와 함께 거부(`deny`, 선택 메모 `reason`/`note`).
  - 기존 `allow`/`deny` 회신 요청과 완전 하위 호환을 유지한다.
  - 포커스 트랩·마운트 자동 포커스·`Esc` 거부는 기존 `approval-card.tsx` 동작을 유지한다.

## 5. 코어 제어 개방

- **모델 목록/전환**:
  - 서버: 설정된 엔드포인트·모델 목록(키·주소 비노출, 이름·ID·`context_window`만) 조회 API(`GET /models` 등) 추가.
  - 프론트: 입력창 하단 모델 선택기, 선택 값을 `TurnRequestBody.model`로 전달.
- **Build / Plan 모드 스위치**:
  - 프론트: 입력창 근처 2상태 토글(기본 Build). Plan 활성 시 `TurnRequestBody.plan_mode = true`를 보내며 상태 표시줄에 시각 구분.
- **언어 전환(`ko`/`en`)**:
  - 프론트 `ui/src/constants/locale/`의 언어 선택을 `localStorage` + 서버 설정과 연동해 즉시 전환.
  - 코어 `crates/snap-core/src/locale/mod.rs`의 `pub use ko::*` 고정 구조는 영향 범위를 실측한 뒤 단계 전환(런타임 조회 함수 vs 서버 경계 문구 전환)한다.

## 6. 작업 공간 완성

- **세션 이름 표시**: `GET /sessions` 응답에 기존 `session_ids`와 함께 메타데이터 배열(`sessions: [{ id, name, updated_at }]`)을 병기해 하위 호환을 지킨다. `SessionList`는 이름이 있으면 이름을 표시하고 없으면 축약 ID를 표시한다.
- **멀티 프로젝트 전환**: 임의 경로 문자열을 신뢰하지 않고(보안 경계), 서버가 관리하는 허용 목록 또는 Tauri 폴더 선택 결과로만 전환한다. 활성 턴 실행 중에는 전환을 차단하거나 확인을 받는다.
- **체크포인트 롤백 UI**: 기존 그림자 Git 체크포인트의 목록 조회·복원 API를 열고, UI에 타임라인/되돌리기 확인 다이얼로그를 둔다(복원 모드는 사용자 확정 범위 적용).

## 7. 모달 접근성 & 로케일

- `Settings`·`CommandPalette`에 `role="dialog"`, `aria-modal="true"`, `aria-label`, `Esc` 닫기, 닫힘 후 트리거 포커스 복귀를 적용한다.
- 신규 UI 문구는 전부 `ui/src/constants/locale/ko/index.ts` 및 `en/index.ts`에 동시 추가한다.
- `Settings`의 `voiceRefine`·`sleepPrevention`은 06-5·06-6에서 서버 영속화 예정임을 안내 문구로 명시해 오해를 막는다.

## 8. 검증 기준

- 단위 테스트: 낙관적 사용자 메시지 표시·중복 방지(`client_id`)·실패 복원·세션 `turns` 복원, 마크다운 XSS 차단, 코드블록 복사/접기, 도구 카드 병합, 승인 4지 요청/회신, 모델·Plan 모드 요청 본문, 세션 이름 렌더링, 모달 Esc/ARIA.
- 통합 테스트: `user_message`·`reasoning_text` SSE 이벤트, `GET /models`, `GET /sessions` 메타데이터, 승인 4지 하위 호환, 체크포인트 API.
- 실브라우저 검증: 전송 즉시 내 메시지 표시 + 실시간 스트리밍 체감 + `browser-test.md` 이관 8건 + 신규 리치 UX 시나리오.
