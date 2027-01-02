# 10-voice 음성 입력: 작업 목록

- 상태: 계획 (결정 89·94·112 기준 정합 완료, 2027-01-02)
- 상위: [plan.md](plan.md) · [spec.md](spec.md)
- 점검 항목 표 정본 포인터: [plan.md](plan.md) `## 착수 전 점검 항목 표` 절.
- 착수 조건: `09-integration` 완료 PASS.

## T1: WebView2 `navigator.gpu` 실측 · 모델 다운로드/SHA-256 · 워커 골격

- 근거: spec AC 1·2, 결정 85·94.
- 범위: WebView2 `navigator.gpu` 실측, HF 용량·라이선스 승인 후 다운로드(진행률·재개/취소)·SHA-256 검증, 워커 전달 경로, ONNX Runtime Web 워커(WebGPU 기본·WASM 폴백).
- 확인: 실측 기록, 해시 검증, 워커 로딩·폴백 표시·실패 시 텍스트 입력 유지.

## T2: WebView 마이크 권한 · 실시간 받아쓰기 UX

- 근거: spec AC 3, 결정 85.
- 범위: Windows WebView2·Linux webkit2gtk 마이크 권한 핸들링, `getUserMedia` 실시간 받아쓰기, Push-to-talk/토글 단축키, 입력 레벨 표시, 무음 임계값(기본 1초) 확정.
- 확인: 권한 허용/거부 처리 및 마이크 입력 → 문장 확정.

## T3: 받아쓰기 정제(옵트인 영속) · 용어 사전 UI

- 근거: spec AC 4·5, 결정 87·107.
- 범위: `GET/POST /settings` 서버 저장 확장으로 정제 옵트인(기본 꺼짐) 영속화, 파일 기반 용어 사전 형식 정의·편집 UI 구현.
- 확인: 설정 재시작 유지, 켬/끔 동작, 사전 변경 즉시 반영.

## T4: 입력창 연동 · 코드/경로 품질 · 음성 종단 시나리오

- 근거: spec AC 6·7, 결정 85·112.
- 범위: 입력창 반영(기존 텍스트와 섞이지 않음), 코드·경로 유지 품질 기록, `09-integration`에서 이관된 음성 포함 종단 시나리오 검증.
- 확인: 받아쓰기 → 정제 → 입력창 전 경로 통과, `llama-server` 0건.

## T-FIN: 구조 점검

- 범위: 미커밋 전체 작업 파일 구조 점검(`docs/tasks/06/10-voice/T-FIN-structure-check.md`) 및 독립 리뷰 PASS.
- 확인: 위반 0건, Rust 게이트 4종(Windows·WSL)·프론트 게이트 통과.
