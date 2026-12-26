# 06-1 재현 대상 분석: 상세 기획

- 상태: done (2026-12-22, 리뷰 4라운드 PASS)
- 상위 문서: [../../06-ui.md](../../06-ui.md)
- 선행: 상위 06 기획 [../../06-ui.md](../../06-ui.md)
- 브랜치: `feature/agent-ui`

## 목적

Craft Anything Deep 모드로 확정 대상을 전수 분석하고, snap 설계와 대조해 장단점·부족분·추가할 것을 정한다.

## 근거(선행 계획 잔여)

- 상위 06 계획 「범위(In)」 재현 검토 절을 이 세부가 받는다.
- 리서치 계승: `.local/research/2026-12-20-06-redefine.md`(Craft Anything 문서), `.local/research/2026-12-20-06-redefine-2.md`(orca·비교 표), `.local/research/2026-12-20-06-redefine-3.md`(관리 도구 전수), 2026-12-20.
- Craft Anything v0.7.0 설치 완료, Ghidra 12.2 + JDK 25 엔진 스토어 `ready`.

## 리서치 및 설계 근거

조사 인덱스는 [`docs/RESEARCH.md`](../../../RESEARCH.md)의 06 행이 정본이고, 이 절은 06-1이 직접 쓴 자료가 어디 있는지 가리키는 표다.

| 자료 | 위치 | 06-1에서 쓴 자리 |
|---|---|---|
| 18종 기능·화면·흐름 조사 | `.local/research/06-analysis/`(`feature-matrix.md`, `ui-survey/`, `runtime-harness/`, `harness-survey/`, `cli-survey/`, `feature-sweep/`) | T1 분석 산출물 전체 |
| 중간 지시·세션 간 대화 13종 행렬 | `.local/research/06-analysis/ui-survey/ca-flow-matrix.md` | T2 결정 83·88 근거 보강 |
| 우측 패널 스택 실측 | `.local/research/2026-12-22-06-terminal-editor.md` | T2 결정 92 근거 |
| 음성인식 모델 벤치마크 | `.local/research/06-analysis/voice/asr-model-compare.md` | T2 결정 85 근거 |
| 감시 이벤트 스트리밍 논문 3종 | `.local/research/2026-12-21-06-monitor-stream.md` | 상위 06 기획 계승(OnTrack 2610.12375, AAE ACM 2026, ResonAct 2609.34701) |
| 컨텍스트 압축·메모리 외부 알고리즘 | `.local/research/06-analysis/external/context-summary-design.md` | 결정 83~85 초안 근거(context-mode, Hindsight) |

## 확정 대상 목록

착수 전 목록(2026-12-21 확정)과 실제 분석 범위(2026-12-22)를 함께 둔다. 차이의 근거는 [../../06-ui.md](../../06-ui.md) 「대상 목록 정정」 표가 받는다.

착수 전 목록:

- 데스크톱 3종: Cursor, Claude(데스크톱), ChatGPT(데스크톱).
- 오케스트레이션 14종: orca, Paseo, Herdr, Conductor, Claude Squad, T3 Code, Vibe Kanban, Nimbalyst, Shep, fan, Open Orchestrator, Spartito, Emdash, Caprock.
- 코딩 에이전트 본체: OpenCode.
- CLI 전용 대상(제외): Codex CLI, Gemini CLI, Cursor CLI, Claude Code.

실제 분석 범위(2026-12-22):

- 설치 앱 5종: Cursor, Claude Desktop, Codex Desktop(ChatGPT 데스크톱), Antigravity, OpenCode Desktop.
- 오케스트레이션 13종: orca, Paseo, Herdr, Claude Squad, T3 Code, Vibe Kanban, Nimbalyst, Shep, fan, Open Orchestrator, Spartito, Emdash, Caprock.
- 코딩 에이전트 본체: OpenCode.

뺀 대상과 이유:

- Conductor: 미설치라 문서 근거만 확보했고 정적 분석 산출물이 없다(사용자 선택 doc_only). 근거: `.local/research/06-analysis/feature-matrix.md`, `cli-survey/round1.txt`.

CLI 전용 대상(제외): Codex CLI, Gemini CLI, Cursor CLI, Claude Code.

## 범위(In)

- Craft Anything Deep 모드로 각 대상 분석(Study 단계).
- 분석 결과를 snap 설계와 대조해 장단점·부족분 정리.
- 추가할 것을 결정으로 확정(결정 80번대).
- 결과를 `docs/RESEARCH.md`와 상위 06 계획 「재현 검토 결과」 절에 기록.

## 비범위(Out)

- Build(재현 구현). 분석 결과는 참고 재료이지 복제 대상이 아니다.
- Check 단계(빌드 검증). Build 백엔드가 없으므로 Study까지만.
- 평가·데이터 수집(07~10).

## 설계 요약

- Craft Anything CLI(`craft-anything-cli`)를 직접 호출해 각 대상을 Study한다.
- Electron 대상은 js 도구셋(`js_sources_restore`·`js_app_map`·module graph)이 코드 수준 분석을 맡고, Ghidra는 네이티브 부분에만 이득.
- 분석 결과는 비교 표로 정리하고, snap에 없는 것을 결정으로 확정한다.
- 금지: 복제 구현, Build 백엔드 감싸기.

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` | 5절 6원칙 | 승인 전에는 문서만 쓴다 | 확인 (2026-12-21) | 해당 없음 |
| 상위 06 계획 | 확정 대상 목록, Deep 모드, Craft Anything 설치 | 대상 전수 분석이 기준 | 확인 (2026-12-21) | 해당 없음 |
| `.local/research/2026-12-20-06-redefine.md` | Craft Anything 문서(README·extending·tools) | js 도구셋 11종, Ghidra 한계 #947 | 확인 (2026-12-21) | 해당 없음 |
| `.local/research/2026-12-20-06-redefine-3.md` | 관리 도구 전수 조사(14종) | 전수 목록이 확정 대상 | 확인 (2026-12-21) | 해당 없음 |
| `docs/DECISIONS.md` | 결정 75~79(서버 형상) | UI가 그대로 계승(결정 75~78) + 커서·interrupt·복구 관행 추가(결정 80) | 확인 (2026-12-21) | 계승: 결정 75~78, 추가: 결정 80 |
| `craft-anything-cli doctor` | 엔진 상태 확인 완료 | - | 확인 (2026-12-21) | 해당 없음 |
| `.local/research/2026-12-21-06-monitor-stream.md` | SSE 커서·interrupt·복구 관행(Kaitoi·Qwen·render) | 세션 커서(`after`), 중간 interrupt, `Last-Event-ID` 복구 | 확인 (2026-12-21) | 결정 80 |
| Dioxus 릴리스 페이지 | 0.7.10 vs 0.8.0-alpha.4 | 기능 동일, 0.7.10 안정판 사용 → 2026-12-23 결정 94로 스택 자체가 Tauri + SolidJS로 바뀜 | 확인 (2026-12-21) | 결정 81 → 결정 94 |

## 리스크

- Craft Anything은 early alpha. 분석 실패 시 snap 비교 재료만 남는다.
- 세 데스크톱 앱의 Electron 여부는 공식 열람분에서 미확인. ASAR 파서로 확인한다.
- Spartito는 저장소 설명문 한 줄만 확인. 상세 미확인.

## 작업계획

| 단계 | 범위 | 금지 | 산출물 | 검증 명령 |
|---|---|---|---|---|
| T1 | 대상별 Study 분석 | 복제 구현, Build 백엔드 감싸기 | 분석 결과 모음 | `craft-anything-cli study --target <대상>` 실행, `.local/research/06-analysis/` 파일 존재 확인 |
| T2 | 비교·부족분 정리 | - | 비교 표 + 결정 초안 | `docs/RESEARCH.md` 행 개수 확인(`grep -c "^| 06" docs/RESEARCH.md`) |
| T3 | 결과 문서화 | - | `docs/RESEARCH.md` + 06-ui.md 「재현 검토 결과」 | `git diff --stat docs/RESEARCH.md docs/plans/06-ui.md` |
| T-FIN | 구조 점검 | - | 구조 점검 표 | 커밋되지 않은 모든 파일 표 작성 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/RESEARCH.md` | 분석 결과 행 추가 | 완료 |
| `docs/plans/06-ui.md` | 「재현 검토 결과」 절 채우기 | 완료 |
| `docs/tasks/06/01-study-inspect/T1-study.md` | 라운드 보고 | 완료 |
| `docs/tasks/06/01-study-inspect/T2-compare.md` | 라운드 보고 | 완료 |
| `docs/tasks/06/01-study-inspect/T3-document.md` | 라운드 보고 | 완료 |
| `docs/tasks/06/01-study-inspect/T-FIN-structure-check.md` | 구조 점검 표 | 완료 |

## DoD

- 확정 대상 전수 분석 완료.
- 비교 표와 결정 초안이 `docs/RESEARCH.md`에 기록됨.
- 리뷰 PASS.