// 터미널 탭 뷰. xterm.js 렌더·WebSocket 브리지·코드블록 실행 수신·@terminal 출력 첨부.
import { Show, createEffect, onCleanup } from "solid-js";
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
import { Button } from "../common/button";
import type { TerminalViewProps } from "./terminal-view.types.ts";

export const TerminalView = (props: TerminalViewProps) => {
  const t = getLocale();
  let containerRef!: HTMLDivElement;
  let termRef: Terminal | null = null;
  let sendInputRef: ((data: string) => void) | null = null;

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
      sendInputRef = (data: string) => sendCommand({ kind: "input", data });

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

      const handleExternalRun = (ev: Event) => {
        const cmd = (ev as CustomEvent<{ command?: string }>).detail?.command;
        if (cmd && sendInputRef) sendInputRef(`${cmd.trimEnd()}\r`);
      };
      window.addEventListener("snap:terminal-run", handleExternalRun);

      term = new Terminal({
        cols: TERMINAL_DEFAULT_COLS,
        rows: TERMINAL_DEFAULT_ROWS,
        scrollback: TERMINAL_SCROLLBACK,
        fontFamily: "Consolas, 'Courier New', monospace",
        fontSize: 13,
      });
      termRef = term;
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
        sendInputRef = null;
        termRef = null;
        window.removeEventListener("snap:terminal-run", handleExternalRun);
        observer?.disconnect();
        containerRef.removeEventListener("keydown", handleAcceleratorKey, true);
        canvas?.removeEventListener("contextlost", handleContextLost);
        socket?.close();
        term?.dispose();
      });
    },
  );

  const handleAttach = () => {
    const selected = termRef?.getSelection().trim() ?? "";
    props.onAttachTerminal?.(selected);
  };

  return (
    <div class="flex h-full min-h-0 flex-col gap-1">
      <Show when={props.onAttachTerminal}>
        <div class="flex shrink-0 justify-end">
          <Button variant="chip" onClick={handleAttach}>
            {t.TERMINAL_ATTACH_BTN}
          </Button>
        </div>
      </Show>
      <div ref={containerRef} class="min-h-0 flex-1 overflow-hidden" aria-label={t.ARIA_TERMINAL} />
    </div>
  );
};
