# 07-core-runtime-wiring: 코어 런타임 프롬프트 · 설정 · 도구 · 감시 배선 복구 — 작업 목록

- 상태: 완료 (2027-01-02 T1~T6·T-FIN PASS)
- 상위: [plan.md](plan.md) · 상세 명세: [spec.md](spec.md) · 대조표: [../parity-checklist.md](../parity-checklist.md)

## T1: 런타임 시스템 프롬프트 개편 · `prompts/`·`rules/` 외부 로더 · `AGENTS.md` 계층 배선
- 작업 문서: [T1-prompt-rules-hierarchy.md](../../../tasks/06/07-core-runtime-wiring/T1-prompt-rules-hierarchy.md)
- 내용: Build/Plan 모드별 시스템 프롬프트, OS·작업폴더 주입, 바이트 예산, 첫 턴 동결, 외부 파일 로더(`.snap/`→`config_dir`→내장 폴백, D116), `project/hierarchy.rs` 서버 배선.
- 테스트: 모드별 프롬프트 조립·예산 절단·첫 턴 동결·외부 로더 우선순위·조상 계층 `AGENTS.md` 단위/통합 시험.
- DoD: AC 1 충족, Rust 게이트 3종 통과, 리뷰 PASS.
- 확인: 1문장 스모크 `SYSTEM_NORMS` 제거 및 `run/request.rs` 계층 배선 확인.

## T2: OpenAI `tool_calls` 직렬화 · 모델 설정 전 필드 · `snap run` 버그 · `/settings` 정합 · 사이드 채팅 비동기화
- 작업 문서: [T2-protocol-config-settings-side.md](../../../tasks/06/07-core-runtime-wiring/T2-protocol-config-settings-side.md)
- 내용: `ChatMessage` `tool_calls`/`tool_call_id` 정식 직렬화(`P-CORE-01`), `ModelConfig` 전 필드 전달(`P-CORE-02`), `run/once.rs` `model_id` 복구(`P-CORE-03`), `/settings` `config_dir` 정본화 및 런타임 즉시 반영(D104), 사이드 채팅 `prepare_async()` 및 선택 모델 반영.
- 테스트: OpenAI `tool_calls`/`tool_call_id` JSON 스냅샷 시험, 모의 서버 전 필드 전달 시험, `config_dir` `/settings` 런타임 반영 시험, 사이드 채팅 비동기 모델 전달 시험.
- DoD: AC 2 충족, Rust 게이트 3종 통과, 리뷰 PASS.
- 확인: `project_dir.join("snap.jsonc")` 및 사이드 채팅 동기 `prepare()` 잔존 0건.

## T3: `read_file` 이미지(D84) · `ask_user` 대화형 질의 · 선택 도구 토글 · `execute` 5종 개방(D68·D115)
- 작업 문서: [T3-multimodal-ask-user-execute.md](../../../tasks/06/07-core-runtime-wiring/T3-multimodal-ask-user-execute.md)
- 내용: 매직 바이트 이미지 판별·5MiB 상한·멀티모달 블록 반환, `ask_user` `ApprovalCard(kind="question")` 대기/회신(`P-UI-13`), 심볼/웹/`execute` 토글(서버+UI), `execute` 브리지 쓰기·명령 5종 개방(승인 게이트 경유).
- 테스트: 매직 바이트 4종·5MiB 초과 거부 시험, `ask_user` 질문 대기/회신 통합 시험, 도구 토글 필터링 시험, `execute` 쓰기 도구 승인 게이트 시험.
- DoD: AC 3 충족, Rust 게이트 3종 + 프론트 lint/build 통과, 리뷰 PASS.
- 확인: `ask_user` 에코 스텁 제거, `execute` 승인 게이트 우회 0건.

## T4: `run_command` 실패 상한 · `jsonschema` 검증(D114) · 승인 `resource` 매칭 · 파일/검색 도구 견고성
- 작업 문서: [T4-tools-schema-approval-robustness.md](../../../tasks/06/07-core-runtime-wiring/T4-tools-schema-approval-robustness.md)
- 내용: `run_command` 실패 8,192자 절단(`P-CORE-04`), `jsonschema`(`default-features = false`) 일괄 검증(`P-CORE-05`), 승인 `resource` 명령/경로 매칭(`P-CORE-07`), `edit_file` 다중/완화/`replace_all`/mtime/diff 미리보기 + `delete_file`·`move_file` 추가(`P-CORE-08`), `grep` `-i`/glob/`-C`/파일명 출력 & `glob` mtime 정렬(`P-CORE-09`).
- 테스트: `cargo deny check`, 실패 출력 절단, `jsonschema` 통과/거부(중첩/`oneOf` 등), 명령/경로 `resource` 매칭, `edit_file`/`delete_file`/`move_file`/`grep`/`glob` 단위 시험.
- DoD: AC 4 충족, Rust 게이트 4종(`cargo deny check` 포함) 통과, 리뷰 PASS.
- 확인: `jsonschema` `default-features = false` 적용, `.git`/비밀 파일 쓰기·삭제 차단 유지.

## T5: LSP 세션 재사용·자동 진단(D57·D113) · MCP 확장(D64) · 체크포인트 격리 및 git 선택 복원(D31·D111)
- 작업 문서: [T5-lsp-mcp-checkpoint.md](../../../tasks/06/07-core-runtime-wiring/T5-lsp-mcp-checkpoint.md)
- 내용: 세션 단위 LSP 프로세스 캐시·종료 정리 + `write_file`/`edit_file` 직후 3초 타임아웃 오류 자동 첨부(`P-CORE-10`), MCP `args`/`env`/`headers`·공유 `export`·프로젝트 `.snap/mcp.jsonc` 로드(`P-CORE-06`), 전역 `DEFAULT_CHECKPOINTS` 제거 및 그림자 git 선택 복원(`P-UI-13`).
- 테스트: 모의 LSP 재사용·종료·3초 타임아웃/미설치 무음 건너뜀 시험, MCP `args`/`env`/`headers`·`export`(비밀 제외) 시험, 멀티 세션 체크포인트 격리 및 선택 턴 복원 시험.
- DoD: AC 5 충족, Rust 게이트 3종 통과, 리뷰 PASS.
- 확인: `DEFAULT_CHECKPOINTS` static 제거, MCP `export`에 비밀 값 미포함.

## T6: 감시·교정 루프 실배선 · 작성 문서 감시 · 반복 교정 전략 · 훅 5종 및 재귀 방지(D55)
- 작업 문서: [T6-monitor-correction-hooks.md](../../../tasks/06/07-core-runtime-wiring/T6-monitor-correction-hooks.md)
- 내용: `ToolRepeatMonitor` 턴 수명 유지, `detect-only` 발행, 교정 결과 SSE 구분, UI 감시 모드 토글(`P-UI-13`), `write_file`/`edit_file` 본문 자동 감시(05 AC 6), `repetition_penalty`/샘플링 교정·사고 예산·CUSUM 반복 감지기 보완, `retry_chain_active` 실배선 및 훅 5종(`SessionStart`/`UserPromptSubmit`/`PreToolUse`/`PostToolUse`/`Stop`/`SessionEnd`) 완성.
- 테스트: `ToolRepeatMonitor` 다중 라운드 수명 시험, `detect-only`·교정 SSE 이벤트 시험, 문서 작성 감시 시험, CUSUM·`repetition_penalty` 시험, 훅 5종·재귀 차단 시험.
- DoD: AC 6 충족, Rust 게이트 3종 + 프론트 lint/build 통과, 리뷰 PASS.
- 확인: 라운드별 `ToolRepeatMonitor` 리셋 제거, 훅 재귀 차단 확인.

## T-FIN: 양쪽 OS 게이트 · 전수 구조 점검 · 독립 리뷰 PASS
- 작업 문서: [T-FIN-structure-review.md](../../../tasks/06/07-core-runtime-wiring/T-FIN-structure-review.md)
- 내용: Windows·WSL Rust 게이트 4종 + 프론트 게이트 + 전수 구조 점검 표(100줄 트리거·타입 분리·주석·이동 잔여) + `parity-checklist.md` 갱신 + 독립 리뷰 PASS.
- 테스트: Windows·WSL `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo deny check`, `npm run lint`, `npm run build`.
- DoD: AC 7 충족, 구조 점검 위반 0건, 독립 리뷰 PASS.
- 확인: `docs/reviews/06/` 리뷰 기록 및 `T-FIN-structure-check.md` 작성 완료.
