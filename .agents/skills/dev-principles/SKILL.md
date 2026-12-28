---
name: dev-principles
description: 코드를 쓰거나 고치거나 리뷰·설계할 때 보는 개발 원칙 색인입니다. 기본은 core.md 1장, 특수 영역만 조건부 잎을 읽습니다.
---

# dev-principles (개발 원칙 색인)

결론: 기본 원칙은 `leaves/core.md` 한 장으로 통합했습니다. 나머지 3개 잎은 해당 영역을 다룰 때만 조건부로 읽습니다. 잎은 자동 스킬이 아닙니다.
용어: 한국어 서술은 "시험"으로 씁니다(`testing`·`test`·파일 이름·명령은 원문 유지).

## 잎 목록

경로: `.agents/skills/dev-principles/leaves/` 기준입니다(정본은 `skills/dev-principles/leaves/`).

| 잎 | 읽는 조건 | 다루는 것 |
|---|---|---|
| `core.md` | **항상 (기본 1장)** | SRP·한곳(폴더) 응집·플랫폼 분기·DRY 재사용 사다리·KISS/YAGNI·관심사 분리(100줄 신호)·명명·오류 처리·주석·작업 방식 |
| `testing.md` | 코드·시험 추가·수정 시 | 시험 전용 트리 분리(예외 없음), 책임용 시험, 버그 재현 시험 |
| `security.md` | 인증·입력·셸·경로·비밀·네트워크 변경 시 | 입력 검증, 경로 탈출 방지, 셸 인자 배열, 비밀 보호 |
| `constants-locale.md` | UI 문구·오류 문구·공유 상수 변경 시 | 사람 문구(`locale`·`localeKey`)와 공유 상수 역할 파일 분리 |

## 호출 표

| 작업 | 기본 읽기 | 조건부 읽기 |
|---|---|---|
| `build` · `review` | `core.md` | 변경 영역에 맞는 잎만 (`testing.md`, `security.md`, `constants-locale.md`) |
| `cloud` Tier 1 · `local` Fast-track | `core.md` | 해당 영역만 |
| `docs` | 없음 (`eli5-clarity`·`workspace-ops` 준수) | 없음 |
| `plan` · `research` · `커밋` | 없음 | 없음 |

## 보고

읽고 확인한 잎만 목록과 1줄 요약으로 보고합니다. 읽지 않은 잎을 "전 항목 확인"이라고 쓰지 않습니다.
