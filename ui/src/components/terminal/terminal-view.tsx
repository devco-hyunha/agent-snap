// 터미널 탭 뷰. xterm.js 렌더와 WebSocket 브리지를 연결하고 입력·리사이즈·가속기 키를 처리한다.
import { createEffect, onCleanup } from "solid-js";
import { Terminal } from "@xterm/xterm";
import "@xterm/xterm/css/xterm.css";
import { getServerToken, getServerAddr } from "../../services/auth";
import { getLocale } from "../../constants/locale";
import {
  TERMINAL_WS_PATH,
  TERMINAL_TOKEN_QUERY,
  TERMINAL_DEFAULT_COLS,
  TERMINAL_DEFAULT_ROWS,
  TERMINAL_SCROLLBACK,
  WEBVIEW2_ACCELERATOR_KEYS,
} from "../../constants/terminal.constants";

/**
 * 터미널 뷰를 그린다. 마운트 시 xterm 인스턴스와 WebSocket을 만들고,
 * 입력·리사이즈를 서버로 보내고, 가속기 키와 컨텍스트 손실을 처리한다.
 *
 * @returns 터미널 뷰
 */
export const TerminalView = () => {
  const t = getLocale();
  let containerRef!: HTMLDivElement;

  createEffect(
    () => {},
    () => {
    let term: Terminal | null = null;
    let socket: WebSocket | null = null;
    let observer: ResizeObserver | null = null;
    let disposed = false;

    const sendCommand = (command: Record<string, unknown>) => {
      if (socket?.readyState === WebSocket.OPEN) {
        socket.send(JSON.stringify(command));
      }
    };

    const buildSocketUrl = async (): Promise<string> => {
      const addr = await getServerAddr();
      const token = await getServerToken();
      const base = addr.length > 0
        ? addr.replace(/^http/, "ws")
        : `${location.protocol.replace("http", "ws")}//${location.host}`;
      const query = token.length > 0 ? `?${TERMINAL_TOKEN_QUERY}=${encodeURIComponent(token)}` : "";
      return `${base}${TERMINAL_WS_PATH}${query}`;
    };

    const handleResize = () => {
      if (!term) return;
      const { clientWidth, clientHeight } = containerRef;
      const cols = Math.max(1, Math.floor(clientWidth / 8));
      const rows = Math.max(1, Math.floor(clientHeight / 16));
      if (term.cols !== cols || term.rows !== rows) {
        // term.resize가 onResize 콜백을 부르므로 resize 명령은 한 번만 전송됨.
        term.resize(cols, rows);
      }
    };

    const handleAcceleratorKey = (event: KeyboardEvent) => {
      const combo = [
        event.ctrlKey ? "Ctrl" : "",
        event.shiftKey ? "Shift" : "",
        event.altKey ? "Alt" : "",
        event.key,
      ].filter(Boolean).join("+");
      if (WEBVIEW2_ACCELERATOR_KEYS.has(combo)) {
        event.preventDefault();
        event.stopPropagation();
      }
    };

    const handleContextLost = () => {
      if (term) term.refresh(0, term.rows - 1);
    };

    term = new Terminal({
      cols: TERMINAL_DEFAULT_COLS,
      rows: TERMINAL_DEFAULT_ROWS,
      scrollback: TERMINAL_SCROLLBACK,
      fontFamily: "Consolas, 'Courier New', monospace",
      fontSize: 13,
    });
    term.open(containerRef);

    term.onData((data) => sendCommand({ kind: "input", data }));
    term.onResize(({ cols, rows }) => sendCommand({ kind: "resize", cols, rows }));

    const canvas = containerRef.querySelector("canvas");
    canvas?.addEventListener("contextlost", handleContextLost);

    observer = new ResizeObserver(handleResize);
    observer.observe(containerRef);

    void (async () => {
      const url = await buildSocketUrl();
      if (disposed) return;
      socket = new WebSocket(url);
      socket.onmessage = async (event) => {
        const data = event.data instanceof Blob ? await event.data.text() : event.data;
        if (disposed) return;
        term?.write(data);
      };
      socket.onclose = () => { socket = null; };
    })();

    containerRef.addEventListener("keydown", handleAcceleratorKey, true);

    onCleanup(() => {
      disposed = true;
      observer?.disconnect();
      containerRef.removeEventListener("keydown", handleAcceleratorKey, true);
      canvas?.removeEventListener("contextlost", handleContextLost);
      socket?.close();
      term?.dispose();
    });
    },
  );

  return <div ref={containerRef} class="h-full w-full overflow-hidden" aria-label={t.ARIA_TERMINAL} />;
};