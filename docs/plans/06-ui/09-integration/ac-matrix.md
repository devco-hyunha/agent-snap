# 06-ui 상위 AC 대조표 (09-integration 마감 기준)

- 기준일: 2027-01-02
- 상위 정본: [../../06-ui.md](../../06-ui.md) · 본 계획: [plan.md](plan.md) · [spec.md](spec.md)
- 참고: 음성 입력 시나리오는 결정 112에 따라 `10-voice` 완료 시점으로 이관하며, `09-integration`에서는 음성 제외 7종 시나리오와 이관 8건 + `J3`를 검증한다.

| 상위 AC | 항목 | 상태 | 충족 근거 / 후속 이관 사유 |
|---|---|---|---|
| **AC 1** | 재현 검토 반영 (`06-1`) | 충족 | 설치 앱 5종·오케스트레이션 13종 분석 완료, 결정 83~92 확정, 독립 리뷰 4라운드 PASS(`docs/reviews/06/06-1-r4.md`). |
| **AC 2** | 실시간 서버 계약 (`06-2`) | 충족 | `snap-core` Axum 서버 세션 관리·턴 실행·SSE(`Last-Event-ID` 복구)·중간 지시 큐(수정·취소, 결정 108)·interrupt·승인 회신(결정 105)·감사 기록·설정 API(`prevent_sleep`·`sleep_prevent_supported`·`language` 포함, 결정 127·128) 완료. |
| **AC 3** | 대화 클라이언트·안정성 (`06-3`·`stability-fix`) | 충족 | 3분할 레이아웃·대화 스트리밍·입력창/첨부·세션 CRUD·승인 카드(`Esc` 거부·포커스 트랩·`kind` 분기)·자동 스크롤·검색 포커스·로케일 분리 완료. |
| **AC 4** | 우측 패널 5탭 (`06-4`·`ux-parity`·`09`) | 충족 | 파일(트리·CodeMirror 6 편집/저장·CRUD·전역 grep)·변경사항(diff 아코디언·스테이징/Hunk 되돌리기/커밋·인라인 코멘트)·터미널(`@xterm/xterm` + `portable-pty` + 다중 탭)·브라우저(iframe 최소형)·사이드 채팅(별도 파일 격리·스트리밍·메인 승격) 5탭 동작. |
| **AC 5** | 리치 대화·UX 빈칸 마감 (`05`·`06`·`07`·`08`·`ux-parity`) | 충족 | 디자인 토큰·비블로킹 대화(`turn_async` 202)·마크다운/Thinking/도구 병합·승인 4지 영속·컨텍스트 압축 엔진(`<snap_state>`·`ctx_search`/`ctx_resume`·다종 `@` 8종·Prompt Caching)·세션 검색/필터·설정 UI 완성. |
| **AC 6** | `snap ui` 통합·Tauri 앱 완성·검증 (`09-integration`) | 충족 | `snap ui [경로]` 분리 실행 런처(결정 125)·`snap-app` `--workspace` 바인딩·멀티 워크스페이스 동적 허용 목록/전환·기동 오류/온보딩 UX·루프백 동적 포트 폴백·단일 인스턴스·graceful shutdown 및 PTY/LSP 일괄 회수·공식 플러그인 5종 + `tray-icon` + `csp`/`devCsp` 분리(결정 126)·`snap-core` 33개 도메인 런타임 다국어(결정 128)·터미널 다중 탭·OS별 슬립 방지 옵트인(`sleep_prevent_supported`, 결정 127)·번들/로딩 실측(`benchmark.md`)·7종 시나리오 및 이관 검증 완료. |
| **AC 7** | 음성 입력·후속 로드맵 연결 (`10`·`11`·`12`) | 후속 계획 이관 | 결정 89·95·109·112에 따라 `10-voice`(WebGPU/WASM 받아쓰기·정제·용어 사전·음성 종단 검증) → `11-a2ui`(A2UI 부분 적용·로컬 LLM 스모크·보안 경계) → `12-next-gen`(12a~12d)을 07 실사용 데이터 수집 이전에 순차 진행. |
