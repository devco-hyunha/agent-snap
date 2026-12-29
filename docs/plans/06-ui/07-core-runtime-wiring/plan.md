# 07-core-runtime-wiring: 코어 런타임 프롬프트 · 설정 · 도구 · 감시 배선 복구

- 상태: 계획 (2026-12-29 전수 감사 기반 작성, 착수 전 승인 대기)
- 상위 문서: [../../06-ui.md](../../06-ui.md)
- 선행: `06-ux-polish` 완료 후 별도 브랜치(`feature/agent-core-runtime-wiring`)에서 착수

## 목적

01~06 전수 감사에서 확인된 **코어 런타임 미연결·반쪽 배선 17건**을 실제 끝단(서버·CLI·UI)까지 복구해, 에이전트가 코딩 작업을 안정적으로 수행하고 설정·도구·감시·훅이 설계대로 작동하게 한다.

## 범위(In)

### A. 런타임 프롬프트 · 외부 파일 분리 · 규칙 계층
1. **런타임 시스템 프롬프트 정식 개편 (18종 분석 반영)**: 1문장 스모크 `SYSTEM_NORMS` 교체 → 기본 코딩 에이전트 행동 지침(탐색→수정→검증·도구/안전 원칙) + **Build / Plan 모드별 전용 프롬프트** + OS·작업폴더 주입 + 항목별/전체 바이트 예산 제한 + 첫 턴 동결.
2. **`prompts/`·`rules/` 외부 설정 파일 분리 (Harness² arXiv 2610.14224)**: 실제 시스템 프롬프트·도구 설명·감시 규칙 외부 파일 및 로더 구현(미존재 시 기본값 폴백).
3. **`AGENTS.md` 조상 방향 계층 읽기 서버 배선 (04-1)**: `run/request.rs` 단일 루트 읽기를 `project/hierarchy.rs` 계층 합본 조립으로 교체.

### B. 모델 · 설정 · 도구 코어 복구
4. **모델 설정 실전달 (D25)**: `ModelConfig.tool_call_form`(`text`/`auto`)·`sampling`·`max_tool_rounds`를 `LoopRequest`에 실제 대입.
5. **`/settings` 경로 정합화 & 런타임 반영 (D104)**: `state.project/snap.jsonc` 오배선 → `config_dir` 정본 수정 + 저장 시 실행 중 서버 설정 즉시 반영.
6. **`read_file` 매직 시그니처 이미지 판별 및 멀티모달 이미지 첨부 (D84)**: `png`/`jpeg`/`gif`/`webp` 매직 바이트 판별, 5MiB 상한(초과 시 미첨부+안내), 멀티모달 이미지 블록 반환.
7. **`ask_user` 실제 대화형 질의/응답 연결**: 서버/대화형 에코 스텁(`success(question)`) 제거 → `ApprovalCard(kind="question")` 대기·회신 연결.
8. **선택 도구 그룹 설정 토글**: 심볼 7종·웹 3종·`execute` 활성화 설정을 UI 설정 화면에 노출.
9. **`execute` 브리지 쓰기·명령 도구 개방 (D68)**: 읽기 전용 4종 고정 해제 → 기존 승인 게이트 재사용으로 쓰기·명령 도구 개방.
10. **`file_diagnostics` LSP 서버 세션 단위 재사용·종료 (D57)**: 호출마다 spawn→kill 제거 → 세션 단위 LSP 프로세스 캐시·재사용 및 세션 종료 시 정리.
11. **MCP 서버 공유용 `export` & 프로젝트 선언 파일 로드 (D64)**: 공유 서버 export 및 프로젝트 MCP 선언 파일 읽기 추가.
12. **체크포인트 격리 & 그림자 git 기반 선택 복원 (D31·D111)**: 전역 `DEFAULT_CHECKPOINTS` static 제거 + 그림자 git 커밋 기준 목록 조회·선택 턴 복원.
13. **사이드 채팅 비동기화 & 모델 반영**: `prepare()` 블로킹 호출 → `prepare_async()` 전환 + 선택 모델 전달.

### C. 감시 · 교정 · 훅 실배선 (05 + 논문군 + D55)
14. **감시·교정 루프 실배선 버그 수정 (05)**: `ToolRepeatMonitor` 턴 전체 수명 유지(라운드 리셋 제거) + `detect-only` 도구 감지 결과 발행 + 교정 결과(`Applied`/`LimitExceeded`) SSE 구분 + UI 감시 모드 설정 토글.
15. **에이전트 작성 문서(`write_file`/`edit_file`) 자동 감시·교정 배선 (05 AC 6)**: 에이전트가 쓰는 파일 본문도 자동 감시·교정 루프에 연결.
16. **언어 혼동·반복 교정 전략 보완 (05 논문군)**: 사문 `repetition_penalty` 실배선 + `frequency_penalty`/`presence_penalty`/`logit_bias`/DRY 샘플러(서버 지원 시)·사고 예산 상한·CUSUM 반복 감지기 보완.
17. **훅 재귀 방지 & 이벤트 5종 완성 (D55)**: `retry_chain_active` 실배선 + 누락 이벤트(`Stop`/`SessionStart`/`SessionEnd`) 연결.

## 비범위(Out)

- 컨텍스트 압축 엔진·`<snap_state>`·`ctx_search`/`ctx_resume`·메모리 재구축(`08-context-memory-engine/`).
- `snap ui` CLI 통합·런타임 다국어 전환·멀티 워크스페이스 실전환·터미널 다중 탭(`09-integration` 이후).
