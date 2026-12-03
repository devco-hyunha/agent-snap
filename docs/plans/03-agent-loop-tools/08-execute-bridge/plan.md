# 03-8 호출 형식 3안 execute 브리지: 상세 기획

- 상태: 계획
- 상위 문서: [../../03-agent-loop-tools.md](../../03-agent-loop-tools.md), 선행: [03-1](../01-tool-trait/plan.md), [03-3](../03-file-tools/plan.md), [03-6](../06-run-command/plan.md)

## 목적

도구를 부르는 대신 JavaScript로 도구를 조합하는 `execute` 브리지(3안)를 1차 읽기 전용으로 만든다. 엔진은 결정 26의 `rquickjs`를 쓴다.

## 범위(In)

- `execute` 도구: 스크립트로 읽기 전용 도구(read_file·grep·glob·list_dir)를 조합해 호출하고, 중간 값을 컨텍스트에 안 올린다. 호출 기록·한도·컨텍스트 요약은 결정 33.
- 엔진: `rquickjs`(기능 `std`+`futures`). ES6 Promise ↔ Rust future 왕복.
- 승인 게이트 결합: 스크립트 안 쓰기·명령 호출은 03-6 승인 게이트 future를 기다린다. 반복마다 게이트를 거친다.
- 1차 허용 도구: read_file·grep·glob·list_dir. write_file·edit_file·run_command는 1차에서 닫는다(run_command만 L1 승인).

## 비범위(Out)

- 쓰기·편집·명령의 스크립트 개방: 03-4 안정화 뒤.
- 다중 호출 조합: 06 판단.
- 원격 샌드박스·GUI: 범위 밖.

## 설계 근거

- OpenCode `execute` 코드 모드: [research/03-tool-calling-forms.md](../../../research/03-tool-calling-forms.md) 2절 3안.
- 결정 26: rquickjs 채택, 기각 후보(boa·deno_core·mlua·JSON 체인·wasm) 근거.
- 결정 25: 3안은 03-8에서 1차 읽기 전용.
- rquickjs 실행 한도(`set_memory_limit`·`set_max_stack_size`·`set_interrupt_handler`·`memory_usage()`. `Memory`·`MemoryLimit` 타입과 `idle_timeout`은 없음): [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-8 rquickjs 실행 한도' 절.

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 | 선행 작업 |
|---|---|---|---|---|---|
| T1 엔진 선택 확정 | rquickjs 0.15.0 기준 확인(라이선스·MSRV·기능) | 코드 도입 | 엔진 선택 메모 | crates.io·docs.rs 열람 | 03-1 |
| T2 execute 브리지 | rquickjs 왕복, 읽기 전용 도구 등록, 승인 게이트 결합 | 쓰기·명령 개방 | execute 도구 + 의존 + 시험 | cargo fmt/clippy/test | T1·03-3·03-6 |
| T3 구조 점검 (미커밋 작업 파일 전수) | 03-8이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다 | 코드 변경·커밋·파일 삭제 | 구조 점검 표 산출물, 위반 잔여 이관 | 주석 전용 경량 게이트 | T1·T2 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/03/08-execute-bridge/T1-engine-selection.md` | 엔진 선택 메모 | 계획 |
| `docs/tasks/03/08-execute-bridge/T2-execute-bridge.md` | execute 브리지 | 계획 |
| `docs/tasks/03/08-execute-bridge/T3-structure-check.md` | 미커밋 작업 파일 전수 구조 점검 | 계획 |

## AC

1. 스크립트가 읽기 전용 도구를 조합해 호출하고 결과를 돌려준다.
2. 스크립트 안 쓰기·명령 호출은 03-6 승인 게이트 future를 기다린다(AC 2 계승).
3. `for (const f of files) write_file(f)`가 반복마다 게이트를 거친다.
4. rquickjs 의존의 라이선스가 결정 4 allow 목록(MIT)에 닿는다.
5. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.

## 리스크

- 엔진 기동 시간·최종 바이너리 크기 실측치 없음. Windows MSVC QuickJS "experimental" 표기는 CI 매트릭스 빌드로 실측. 둘 다 실패하면 `bindgen` 기능을 열고, 그 뒤에도 막히면 JSON 호출 체인 경로로 유지.
- MSRV 1.87을 개발 환경이 넘는지 CI 매트릭스로 확인.

## DoD

AC 충족, 검증 통과(Windows 로컬·WSL Ubuntu 게이트 3종), 리뷰 PASS(`docs/reviews/03/`), Windows·Linux 동등 확인, 구조 점검 표 산출물·위반 잔여 같은 계획 이관.
