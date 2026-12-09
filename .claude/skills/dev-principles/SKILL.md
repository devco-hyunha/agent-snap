---
name: dev-principles
description: 코드를 쓰거나 고치거나 리뷰·설계할 때 보는 개발 원칙 색인입니다. 호출 표가 고른 잎만 읽습니다.
---

# dev-principles (개발 원칙 색인)

결론: 본문은 `leaves/` 잎 파일입니다. 호출 표가 고른 잎만 읽습니다. 잎은 자동 스킬이 아닙니다.
용어: 한국어 서술은 "시험"으로 씁니다. `testing`·`test`, 잎 파일 이름, `testing PASS`, 명령은 원문 그대로 둡니다.

## 적용 우선순위

프로젝트 규칙이 다루지 않는 부분의 기본 기준으로만 씁니다. 우선순위는 하네스 문서 1절을 따릅니다.

## 잎 목록

경로: `.agents/skills/dev-principles/leaves/` 기준입니다. 도구별 스킬 경로는 하네스 문서 2절 표를 따릅니다. 정본은 `skills/dev-principles/leaves/`입니다(3벌 동기화).

| 잎 | 다루는 것 |
|---|---|
| `solid.md` | SOLID, 한곳(응집) 정본, 플랫폼 분기 |
| `dry.md` | 중복 금지와 재사용 사다리 |
| `kiss-yagni.md` | 단순함과 과잉 추상화 금지 |
| `separation.md` | 관심사 분리와 100줄 신호 |
| `naming.md` | 이름과 함수 |
| `errors.md` | 오류 처리 |
| `security.md` | 보안 기본 |
| `testing.md` | 시험 |
| `comments.md` | 주석과 정리 |
| `workflow.md` | 작업 방식(호출부 검색·확인) |
| `constants-locale.md` | 상수와 사람 문구 분리 |

## 호출 표

| 플레이북·일 | 지정 잎 |
|---|---|
| build · review | solid · dry · kiss-yagni · separation · naming · errors · security · testing · comments · workflow · constants-locale |
| fast-track | dry · kiss-yagni · comments · workflow |
| docs | comments · workflow |
| overnight | 없음(작업마다 build · review 행을 씁니다) |
| 커밋 | 없음(`git-harness`를 따릅니다) |
| plan · research · install-sync | 없음 |

## 보고

지정 잎 목록과 잎마다 1줄을 씁니다. 읽지 않은 잎을 "전 항목 확인"이라고 쓰지 않습니다.
