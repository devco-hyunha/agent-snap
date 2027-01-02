# 10-voice 음성 입력: 상세 기획

- 상태: 계획 (결정 112로 `10-voice` 재정렬, 2027-01-02 `Take control` 분리 및 세부 명세 보강)
- 상위 문서: [../../06-ui.md](../../06-ui.md) · 대조표: [../parity-checklist.md](../parity-checklist.md)
- 선행: `09-integration` 완료 후 착수

## 목적

Tauri 웹뷰(WebView2·webkit2gtk) WebGPU 워커에서 Cohere Transcribe 2.0 Nano(ONNX q4)를 돌려 실시간 받아쓰기를 구현하고, STT 원문을 로컬 모델로 문장 정제해 입력창에 넣는다(결정 85·87). `llama-server`는 쓰지 않는다.

## 근거(선행 계획 잔여)

- 선행 계획 `docs/plans/06-ui/09-integration/tasks.md` `## 잔여`에서 이관된 음성 입력 및 음성 포함 종단 시나리오 검증(결정 112)을 이 계획에서 마감한다.
- 결정 94 약점(WebView2 `navigator.gpu` 지원 실측)과 결정 87·107 받아쓰기 정제 옵트인(`GET/POST /settings` 영속화)·용어 사전 편집 UI를 함께 마무리한다.

## 범위(In)

- **WebView2 `navigator.gpu` 실측**: Tauri WebView2 런타임에서 WebGPU 지원 여부를 먼저 실측해 기록한다(결정 94 약점 해소).
- **모델 내려받기 · SHA-256 검증 · 전달 경로 (`P-APP-06`)**: Hugging Face 용량·라이선스 승인(`PROJECT_RULES.md`) 후 사용자 설정 폴더에 다운로드(진행률·재개/취소 지원) 및 SHA-256 검증, 내장 Axum 정적 스트리밍 또는 Tauri asset protocol로 JS 워커에 안전 전달.
- **Tauri WebView 마이크 권한 핸들링 (`P-APP-06`)**: Windows WebView2(`PermissionRequested`)·Linux webkit2gtk에서 `getUserMedia` 권한 허용/거부 처리.
- **ONNX Runtime Web 워커**: WebGPU 기본, 미지원 시 WASM 폴백 및 UI 상태 표시.
- **실시간 받아쓰기 UX (`P-APP-06`)**: 무음 1초(설정 가능 임계값) 확정, Push-to-talk/토글 단축키, 입력 레벨 표시.
- **받아쓰기 정제(옵트인) & 용어 사전 (`P-APP-06`, 결정 87·107)**: `GET/POST /settings` 서버 저장 확장으로 영속화, 파일 기반 용어 사전 형식·경로·편집 UI 제공.
- **입력창 연동 및 음성 포함 종단 시나리오 검증**: `09-integration`에서 이관된 음성 시나리오를 여기서 최종 확인.

## 비범위(Out)

- `llama-server` 구동(결정 85 배제), TTS·음성 명령.
- 내장 브라우저 `Take control` · Computer Use(결정 89: 음성 뒤 별도 단계 `12-next-gen` 12d로 분리).
- `snap ui` 통합·슬립 방지(`09-integration/`).

## 착수 전 점검 항목 표

| 확인한 출처 | 확인한 항목 | 나온 추가 점검점 | 사용자 확인 여부 | 결정 번호 |
|---|---|---|---|---|
| `harness/HARNESS.md` | 5절 6원칙 | 승인 전에는 문서만 쓴다 | 확인 (2026-12-22) | 해당 없음 |
| 결정 85·87·89 | Cohere Nano(286MB)·정제/사전·`Take control` 분리 | `Take control` 제외, `llama-server` 배제, 저장소 모델 미커밋 | 확인 (2027-01-02) | 결정 85·87·89 |
| 결정 94·107·112 | Tauri WebView2·설정 영속·`09` 후속 순서 | `navigator.gpu` 실측·마이크 권한·모델 전달 경로·음성 종단 검증 포함 | 확인 (2027-01-02) | 결정 94·107·112 |

## 작업계획

| 단계 | 범위 | 금지 | 산출물 | 검증 명령 |
|---|---|---|---|---|
| T1 | WebView2 `navigator.gpu` 실측 + HF 승인·다운로드(재개/취소)·SHA-256 검증 + 모델 전달 경로 + 워커 골격(WebGPU/WASM) | 모델 커밋, 승인 없는 다운로드 | 실측 기록·워커 골격 | 해시 검증·워커 로딩·폴백 표시 |
| T2 | WebView2/webkit2gtk 마이크 권한 + `getUserMedia` 실시간 받아쓰기 + Push-to-talk/토글·입력 레벨·무음 임계값 | TTS·음성 명령 | 받아쓰기 UX | 마이크 입력 → 문장 확정 |
| T3 | 받아쓰기 정제 옵트인(`GET/POST /settings` 영속) + 용어 사전 파일 형식·편집 UI | 기본 켜기, 용어 하드코딩 | 정제·사전 UI | 설정 영속·사전 변경 반영 |
| T4 | 입력창 연동 + 코드·경로 품질 확인 + 음성 포함 종단 시나리오 검증 | `Take control` 혼입 | 입력창 반영·종단 기록 | 받아쓰기 → 정제 → 입력창 전 경로 |
| T-FIN | 구조 점검 | - | `T-FIN-structure-check.md` | 전수 표 + 독립 리뷰 PASS |

## DoD

- WebView2 `navigator.gpu` 실측, HF 승인·SHA-256 검증, WebView 마이크 권한, WebGPU/WASM 폴백이 동작한다.
- Push-to-talk/토글·입력 레벨·무음 확정·정제 옵트인 영속(`GET/POST /settings`)·용어 사전 파일/편집 UI가 동작한다.
- 음성 포함 종단 시나리오가 통과하고 `llama-server`·저장소 모델 커밋이 없다.
- Rust 게이트 4종(Windows·WSL)·프론트 게이트 통과, 독립 리뷰 PASS.
