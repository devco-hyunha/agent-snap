# 결정 106: 세션 이름 변경·아카이브 서버 라우트 신설 (2026-12-26 사용자 지시)

## 결정

- 세션 이름 변경과 아카이브는 세션 폴더에 남는 **메타데이터 파일**로 처리하고, 두 개의 라우트를 신설한다.
  - `PATCH /sessions/{session_id}`: 본문의 `name` 한 칸을 받아 메타데이터 파일에 기록한다.
  - `DELETE /sessions/{session_id}`: 세션 파일을 아카이브 폴더로 옮긴다(영구 삭제하지 않음).
- 메타데이터 파일 경로는 `<working_dir>/.snap/sessions/<session_id>.meta.json`, 내용은 `{ "name": "<이름>" }` 한 칸만 둔다.
- 아카이브 경로는 `<working_dir>/.snap/sessions-archive/`로 옮긴다. 기록은 남기므로 영구 삭제가 아니다(하네스 5절 2번과 같은 취지).
- 목록 조회(`GET /sessions`)는 메타데이터 파일이 있으면 그 이름을, 없으면 세션 ID를 그대로 싣는다.
- 인증은 다른 세션 라우트와 같은 Bearer 키 검증을 쓰고, 접근 범위 확인은 기존 지목 라우트와 같은 경로를 쓴다.

## 이유

06-3 T6(세션 생성·선택 UI)의 완료 조건에 "이름 변경·아카이브"가 있고, 2026-12-26 감사에서 서버 라우트가 없어 멈춤으로 올라왔다. 사용자가 "서버 라우트 추가해. 왜 자꾸 미뤄. 미루지 마"라고 지시했다.

## 적용 대상

- 서버: `crates/snap-core/src/session/store.rs`(메타데이터 읽기·쓰기·아카이브 함수), `crates/snap-core/src/server/session/routes.rs`, `crates/snap-core/src/server/listener/routes.rs`, `crates/snap-core/src/consts/server.rs`
- 프론트: `ui/src/features/session/`(이름 변경·아카이브 동작)
- 문서: `docs/plans/06-ui/03-dioxus-client/tasks.md` T6 행

## 관련

결정 103(세션 목록 라우트), 결정 76·77(설정·세션 파일), 결정 98(이름 변경·아카이브 N10)