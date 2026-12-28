// 터미널 탭 상수. WebSocket 경로·기본 크기·가속기 키 목록을 한곳에 둔다.
// 터미널 WebSocket 라우트 경로. 서버 consts 정본과 같은 문자열.
export const TERMINAL_WS_PATH = "/terminals";
// 터미널 WebSocket 인증 토큰 쿼리 이름. 서버 정본과 같은 문자열.
export const TERMINAL_TOKEN_QUERY = "token";
// 기본 터미널 크기. 서버 pty 정본(80x24)과 일치시킨다.
export const TERMINAL_DEFAULT_COLS = 80;
export const TERMINAL_DEFAULT_ROWS = 24;
// 스크롤백 보관 행 수. 소유권은 xterm.js에 둔다(결정 86).
export const TERMINAL_SCROLLBACK = 1000;
// WebView2가 삼키는 브라우저 가속기 키. 앱에서 차단해야 터미널 입력이 살붙는다.
export const WEBVIEW2_ACCELERATOR_KEYS: ReadonlySet<string> = new Set([
  "F5",
  "F6",
  "F11",
  "F12",
  "Ctrl+R",
  "Ctrl+Shift+R",
  "Ctrl+N",
  "Ctrl+T",
  "Ctrl+W",
  "Ctrl+Shift+N",
  "Ctrl+Shift+T",
  "Alt+Left",
  "Alt+Right",
  "Alt+Home",
]);