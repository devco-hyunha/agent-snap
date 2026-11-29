# 03-3 파일 도구·검색 도구·비밀 파일 차단: 상세 기획

- 상태: 계획
- 상위 문서: [../../03-agent-loop-tools.md](../../03-agent-loop-tools.md), 선행: [03-1](../01/plan.md) (완료·T2 구조 점검·잔여 R1·R2(T3) 확정, `feature/agent` 병합), [03-2](../02/plan.md) (완료·T3 점검 잔여 R1(T4)·작업 전체 리뷰 확정, PR #20으로 `feature/agent` 병합 완료)

## 목적

`Tool` 트레이트로 파일 읽기·쓰기·편집과 목록·검색 도구를 구현하고, 작업 폴더 경계와 비밀 파일 차단을 붙인다.

## 범위(In)

- read_file, write_file, edit_file(정확한 문자열 교체, 일치가 하나가 아니면 이유를 담아 실패), list_dir, glob, grep.
- 작업 폴더 경계: `..`, 절대 경로, 심볼릭 링크로 작업 폴더 밖에 쓰는 것을 거부한다.
- 비밀 파일 차단: 파일 도구는 사용자 설정 폴더와 작업 폴더(하위 폴더 포함)의 `snap.jsonc`와 `credentials.jsonc`를 읽거나 쓰지 않고 목록·검색 결과로도 내보내지 않는다. `.env` 계열도 차단 목록에 넣는다.
- 읽기 상한: 큰 파일 기본 읽기 거부, 앞부분만 읽기, 모델에 넘기는 결과 잘림. 구간 읽기(`offset`·`limit`)를 공식 경로로 둔다.
- grep·glob은 고정 제외(`.git`, `target`)만 하고 `.gitignore` 규칙 해석은 미적용.

## 비범위(Out)

- run_command: 03-6.
- execute 브리지의 읽기 전용 조합: 03-8.
- `.gitignore` 규칙 해석: 미적용(범위 밖).

## 설계 근거

- 코드 편집 형식(2604.27296): 줄 번호 diff 없이 정확한 문자열을 찾아 바꾼다. 상세: [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-3 파일 읽기 상한과 구간 읽기' 절의 '코드 편집 출력 형식' 항목.
- 비밀 파일 차단 관례(opencode·Codex·Claude Code): 같은 파일 '설정·키 위치와 비밀 파일 차단' 절.
- 결정 24: 작업 폴더 경계·비밀 파일 차이는 현행 유지, 격리는 보류.
- 읽기 상한 관례(OpenCode 페이지당 2,000줄·50KiB, Claude Code 25,000토큰·256KB 초과 거부): [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-3 파일 읽기 상한과 구간 읽기' 절.
- ripgrep 근거(`.gitignore` 기본 존중, "high match counts also tend to both tank performance", 상한 `-m`·`-M`·`--max-bytes`): [research/03-agent-loop-tools.md](../../../research/03-agent-loop-tools.md) '03-3 ripgrep 성능과 `.gitignore` 기본 존중' 절.

## 작업계획

| 작업 | 범위 | 금지 | 산출물 | 검증 명령 | 선행 작업 |
|---|---|---|---|---|---|
| T1 읽기·쓰기·편집 도구 | read_file·write_file·edit_file, 검색-치환, 다중 일치 실패, 읽기 상한과 구간 읽기(`offset`·`limit`) | run_command, 경로 경계 | 도구 파일 + 시험 | cargo fmt/clippy/test | 03-1 |
| T2 목록·검색 도구 | list_dir·glob·grep, 고정 제외 | `.gitignore` 해석 | 도구 파일 + 시험 | cargo fmt/clippy/test | T1 |
| T3 경로 경계·비밀 차단 | 작업 폴더 밖 거부, `snap.jsonc`·`credentials.jsonc` 차단 | `.env` 계열(별도 작업) | 경계·차단 모듈 + 시험 | cargo fmt/clippy/test | T1·T2 |
| T4 `.env` 계열 차단 | `.env`·`.env`로 시작하는 파일 읽기·쓰기·목록·검색 차단 | 규칙 해석 일반화 | 차단 모듈 확장 + 시험 | cargo fmt/clippy/test | T3 |
| T5 구조 점검 (미커밋 작업 파일 전수) | 03-3이 만든 파일 전수를 PROJECT_RULES 개발 규칙에 견줘 표로 남긴다 | 코드 변경·커밋·파일 삭제 | 구조 점검 표 산출물, 위반 잔여 이관 | 주석 전용 경량 게이트 | T1~T4 |

## 작업 파일

| 파일 | 작업 | 상태 |
|---|---|---|
| `docs/tasks/03/03-file-tools/T1-file-write-tools.md` | 읽기·쓰기·편집 | 계획 |
| `docs/tasks/03/03-file-tools/T2-list-search-tools.md` | 목록·검색 | 계획 |
| `docs/tasks/03/03-file-tools/T3-path-guard.md` | 경로 경계·비밀 차단 | 계획 |
| `docs/tasks/03/03-file-tools/T4-env-block.md` | `.env` 계열 차단 | 계획 |
| `docs/tasks/03/03-file-tools/T5-structure-check.md` | 미커밋 작업 파일 전수 구조 점검 | 계획 |

## AC

1. 작업 폴더 밖 쓰기를 거부하고, edit_file 다중 일치 실패를 테스트로 확인한다(AC 2 계승).
2. 사용자 설정 폴더와 작업 폴더의 `snap.jsonc`·`credentials.jsonc`를 파일 도구가 다루지 않음을 테스트로 확인한다.
3. `.env` 계열 읽기·쓰기 거부와 목록·검색 결과 제외를 테스트로 확인한다.
4. 큰 파일 기본 읽기 거부와 구간 읽기(`offset`·`limit`)가 동작한다.
5. 게이트 3종 통과, 테스트 밖 `unwrap`/`expect`/`panic` 0건, 공개 항목에 한국어 문서 주석.

## 리스크

- `run_command`로 비밀 파일을 읽는 우회는 이름 규칙으로 다 막을 수 없다(03-6의 실행 전 확인으로 막고 스모크에 한계 기록).

## DoD

AC 충족, 검증 통과(Windows 로컬·WSL Ubuntu 게이트 3종), 리뷰 PASS(`docs/reviews/03/`), 구조 점검 표 산출물·위반 잔여 같은 계획 이관.
