# 03-3 파일 도구·검색 도구·비밀 파일 차단: 상세 기획

- 상태: 완료 (착수 승인 완료 2026-11-30. T1~T5 구현·구조 점검·잔여 R1~R14 해소, 독립 리뷰 PASS 기록 `docs/reviews/03/03-3-*`. PR #21로 `feature/agent` 병합 완료 (2026-12-01). 저장소 전체 전수 구조 점검(시험 303종 표)까지 반영. 큰 파일 거부·열기 보강·`.git` 쓰기 거부는 유지보수 `03-boundary-read-fix` T3·T4·T7·단위 PASS·T11 PASS·`feature/agent` 병합 완료(2026-12-02))
- 상위 문서: [../../03-agent-loop-tools.md](../../03-agent-loop-tools.md), 선행: [03-1](../01-tool-trait/plan.md) (완료·T2 구조 점검·잔여 R1·R2(T3) 확정, `feature/agent` 병합), [03-2](../02-agent-loop/plan.md) (완료·T3 점검 잔여 R1(T4)·작업 전체 리뷰 확정, PR #20으로 `feature/agent` 병합 완료)

## 목적

`Tool` 트레이트로 파일 읽기·쓰기·편집과 목록·검색 도구를 구현하고, 작업 폴더 경계와 비밀 파일 차단을 붙인다.

## 범위(In)

- read_file, write_file, edit_file(정확한 문자열 교체, 일치가 하나가 아니면 이유를 담아 실패), list_dir, glob, grep.
- 작업 폴더 경계: `..`, 절대 경로, 심볼릭 링크로 작업 폴더 밖에 쓰는 것을 거부한다.
- 비밀 파일 차단: 파일 도구는 사용자 설정 폴더와 작업 폴더(하위 폴더 포함)의 `snap.jsonc`와 `credentials.jsonc`를 읽거나 쓰지 않고 목록·검색 결과로도 내보내지 않는다. `.env` 계열도 차단 목록에 넣는다.
- 읽기 상한: 줄 2,000 + 바이트 50KiB 중 하나라도 넘으면 기본 읽기 거부(결정 27). 구간 읽기(`offset`·`limit`)를 공식 경로로 둔다. 모델에 넘기는 결과 잘림은 8,192자(결정 28).
- `.git` 쓰기 거부: `write_file`·`edit_file` 경로에 `.git`이 포함되면 거부(결정 37). 구현은 유지보수 T7.
- grep·glob은 고정 제외(`.git`, `target`)만 하고 `.gitignore` 규칙 해석은 미적용.

## 비범위(Out)

- run_command: 03-6.
- execute 브리지의 읽기 전용 조합: 03-8.
- `.gitignore` 규칙 해석: 미적용(범위 밖).

## 설계 근거

- 코드 편집 형식(2604.27296): 줄 번호 diff 없이 정확한 문자열을 찾아 바꾼다. 상세: [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-3 파일 읽기 상한과 구간 읽기' 절의 '코드 편집 출력 형식' 항목.
  - 채택: 줄 번호 없는 검색-치환. 논문이 패스 적용을 AST 해석 없는 텍스트 검색·치환으로 두는 것과 같다.
  - 미적용: BlockDiff·FuncDiff·AdaEdit(모델 파인튜닝 요구 → snap은 파인튜닝을 하지 않음). 형식별 실패율 비교는 작업 07(실사용 데이터 수집).
- 비밀 파일 차단 관례(opencode·Codex·Claude Code): 같은 파일 '설정·키 위치와 비밀 파일 차단' 절.
  - 채택: `.env`·`.env*`와 설정·자격 파일을 파일 도구에서 차단.
  - 미적용: OpenCode형 승인 요청(ask). snap은 차단(deny)로 두고 승인 화면은 03-6.
- 결정 24: 작업 폴더 경계·비밀 파일 차이는 현행 유지, 격리는 보류.
- 읽기 상한 관례(OpenCode 페이지당 2,000줄·50KiB, Claude Code 25,000토큰·256KB 초과 거부): [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-3 파일 읽기 상한과 구간 읽기' 절.
  - 채택: 페이지당 줄 수·용량 두 축 상한(사용자 승인 2026-11-30: 줄 2,000 + 바이트 50KiB 둘 다) + `offset`·`limit` 구간 읽기 + 잘림 안내. 인덱스 결정 27·28.
  - 미적용: Claude Code `allow_large: true`(통째 읽기 허용). 로컬 LLM은 컨텍스트 상한 관리가 불명확.
- ripgrep 근거(`.gitignore` 기본 존중, "high match counts also tend to both tank performance", 상한 `-m`·`-M`·`--max-bytes`): [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-3 ripgrep 성능과 `.gitignore` 기본 존중' 절.
  - 채택: ripgrep 기본 동작 그대로, `.gitignore` 존중 설정 플래그 없음. 목록 도구는 고정 제외(`.git`·`target`)만. 출력 상한 `-m`·`-M`·`--max-bytes`.
  - 미적용: `.gitignore` 규칙 직접 해석(구현). ripgrep 기본 동작에 맡기면 충분하고, 규칙 해석은 범위 밖이다. `-uuu`·`--sort path`·`--pre`도 노출하지 않는다.
- 논문 번역(착수 시점, PROJECT_RULES 26~28행): `.local/research/03-agent-loop-tools/`에 4편(2604.27296, 읽기 상한 관례, 비밀 파일 차단 관례, ripgrep)을 요약 번역으로 뒀다. 원문 링크는 직접 열어 확인한 것만 적었다.

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 | 선행 작업 |
|---|---|---|---|---|---|
| T1 읽기·쓰기·편집 도구 | read_file·write_file·edit_file, 검색-치환, 다중 일치 실패, 읽기 상한과 구간 읽기(`offset`·`limit`) | run_command, 경로 경계 | 도구 파일 + 시험 | cargo fmt/clippy/test | 03-1 |
| T2 목록·검색 도구 | list_dir·glob·grep, 고정 제외 | `.gitignore` 해석 | 도구 파일 + 시험 | cargo fmt/clippy/test | T1 |
| T3 경로 경계·비밀 차단 | 작업 폴더 밖 거부, `snap.jsonc`·`credentials.jsonc` 차단 | `.env` 계열(별도 작업) | 경계·차단 모듈 + 시험 | cargo fmt/clippy/test | T1·T2 |
| T4 `.env` 계열 차단 | `.env`·`.env`로 시작하는 파일 읽기·쓰기·목록·검색 차단 | 규칙 해석 일반화 | 차단 모듈 확장 + 시험 | cargo fmt/clippy/test | T3 |
| T5 구조 점검 (미커밋 작업 파일 전수) | 03-3이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다 | 코드 변경·커밋·파일 삭제 | 구조 점검 표 산출물, 위반 잔여 이관 | 주석 전용 경량 게이트 | T1~T4 |
| R1 타입 분리·`support` 나눔 (완료) | `tools/search.rs` 타입 2종을 `tools/search/types.rs`로 분리, `tools/support.rs`를 `tools/support/arguments.rs`(인자·경로)와 `tools/support/texts.rs`(문구 조립)로 나눔 | 동작·시그니처 유지 | 분리된 파일 + 호출부 갱신 | 게이트 3종 | T5 |
| R2 시험 재료 합치기 | 파일·검색·가드 시험 재료 중복을 시험 재료 공용 한곳으로 합침 | 시험 동작·단정 변경 | 공용 재료 파일 + 3개 시험 트리 import | 게이트 3종 | T5 |
| R3 잘림·경로 안내 시험 | 차단 안내 경로 미포함, `list_dir`·`glob` 상한 초과 잘림 안내 시험 추가 | 제품 코드 동작 변경 | 시험 파일 3종 | 게이트 3종 | T5 |
| R4 `guard` 접두 하위 폴더 묶기 (완료) | `tools/guard.rs`·`path_guard.rs`·`secret_guard.rs`를 `tools/guard/` 하위(`mod.rs`·`entry.rs`·`path.rs`·`secret.rs`)로 묶고 접두 되풀 제거 | 로직·시그니처 유지 | `guard/` 하위 파일 + 호출부 import 갱신 | 게이트 3종 | T5 |
| R5 저장소 전체 구조 점검 | 저장소 전체(제품 소스·시험·크레이트 설정·문서)를 개발 규칙에 견줘 표로 남긴다 | 코드 변경·커밋·파일 삭제 | 구조 점검 표 산출물, 위반 잔여 이관 | 주석 전용 경량 게이트 | R1~R4 |
| R5-잔여 R5~R14 (완료) | `snap.jsonc` 자리 정리, 계획 세부 순번 폴더 이름 정렬, 라운드 로그·리뷰 좌표 정렬, `tests/client`·`tests/agent` 접두 하위 폴더 묶기, `tests/agent` 본문 조립 중복 정리, 함수 1개 전용 파일 2종 정리, `tests` 100줄 초과 SRP 근거 12종 기록, `tests/model/status.rs` 요구 분리 | 임의 삭제·내용 변경·시험 로직 변경 | 정리된 문서 경로, 시험 트리 폴더 구조, `tests/agent` 공용 보조 | 문서 연쇄 확인, 게이트 3종 | R5 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/03/03-file-tools/T1-file-write-tools.md` | 읽기·쓰기·편집 | 완료 (r1 미달 major 2·minor 4 → 잔여 보정 → r2 미달 major 1·minor 2 → 로그 기록·독스트링 보정·코드 확정) |
| `docs/tasks/03/03-file-tools/T1-residual-fix.md` | T1 잔여 보정(리뷰 미달 4건 + SRP 분리) | 완료 (r2 지적 해소, HARNESS 9절로 r3 미옴) |
| `docs/tasks/03/03-file-tools/T2-list-search-tools.md` | 목록·검색 | 완료 (r1 미달 major 2·minor 3 → 잔여 보정 → r2 PASS → r3 미달 minor 1(로그 지게) → fmt 로그 생성·해소) |
| `docs/tasks/03/03-file-tools/T2-residual-fix.md` | T2 잔여 보정(r1 미달 5건) | 완료 (r2 PASS, r3 minor 1 해소) |
| `docs/tasks/03/03-file-tools/T3-path-guard.md` | 경로 경계·비밀 차단 | 완료 (r1 미달 minor 2 → 잔여 보정 → r2 미달 minor 1(상태 줄) → 상태 줄 갱신·코드 확정) |
| `docs/tasks/03/03-file-tools/T3-residual-fix.md` | T3 잔여 보정(r1 미달 minor 2건) | 완료 (r2 minor 1 해소, HARNESS 9절로 r3 미옴) |
| `docs/tasks/03/03-file-tools/T4-env-block.md` | `.env` 계열 차단 | 완료 (r1 미달 minor 2(fmt 로그 근거) → 로그 재생성·라운드 보고 갱신, HARNESS 9절로 r2 미옴) |
| `docs/tasks/03/03-file-tools/T5-structure-check.md` | 미커밋 작업 파일 전수 구조 점검 | 완료 (r1 표 82종 채움·위반 7건(major 2·minor 5) → r1 미달 minor 4 표 정정 → r2 미달 minor 1(라운드 보고 SRP 근거) 해소. 잔여 R1·R2·R3·R4 이관. 표 산출물 `T5-structure-check-table.md`, 리뷰 `03-3-t5-r1.md`·`03-3-t5-r2.md`) |
| `docs/tasks/03/03-file-tools/R1-R4-structure-residual.md` | 잔여 R1~R4 구조 보정 | 완료 (R1~R4 반영 → r1 미달 minor 2(로그 규격·경로 설명) → 문서 정합 해소, HARNESS 9절로 r2 미옴. 시험 565건) |
| `docs/tasks/03/03-file-tools/R5-full-structure-table.md` | 저장소 전체 구조 점검 표 | 완료 (저장소 전체 대상 표 채움. major 0·minor 11, 잔여 R5·R6·R7·R8·R9 이관) |
| `docs/tasks/03/03-file-tools/R10-common-materials.md` | R10 잔여 `tests/common/materials.rs` 자리 판단 근거 | 완료 (판단만 기록, 코드 이동 없음. 이동 잔여는 메인 승인 대기) |

## AC

1. 작업 폴더 밖 쓰기를 거부하고, edit_file 다중 일치 실패를 테스트로 확인한다(AC 2 계승).
2. 사용자 설정 폴더와 작업 폴더의 `snap.jsonc`·`credentials.jsonc`를 파일 도구가 다루지 않음을 테스트로 확인한다.
3. `.env` 계열 읽기·쓰기 거부와 목록·검색 결과 제외를 테스트로 확인한다.
4. 큰 파일 기본 읽기 거부가 거부 정본이다. 줄 2,000 또는 바이트 50KiB를 넘으면 기본 읽기를 거부하고, 구간 읽기(`offset`·`limit`)가 동작한다(결정 27).
5. `write_file`·`edit_file`이 경로에 `.git`을 포함하면 거부한다(결정 37). 구현은 유지보수 T7.
6. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.

## 리스크

- `run_command`로 비밀 파일을 읽는 우회는 이름 규칙으로 다 막을 수 없다(03-6의 실행 전 확인으로 막고 스모크에 한계 기록).

## DoD

AC 충족, 검증 통과(Windows 로컬·WSL Ubuntu 게이트 3종), 리뷰 PASS(`docs/reviews/03/`), 구조 점검 표 산출물·위반 잔여 같은 계획 이관.
