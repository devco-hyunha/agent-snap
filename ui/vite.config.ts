import { defineConfig } from "vite";
import tailwindcss from "@tailwindcss/vite";
import solid from "@solidjs/vite-plugin";
import { CORE_SERVER_DEFAULT } from "./src/constants/server.constants.ts";
import { TERMINAL_TOKEN_QUERY } from "./src/constants/terminal.constants.ts";

// 브라우저 개발 경로: /sessions 요청을 코어 Axum 서버로 보낸다.
// 코어 서버 주소는 환경 변수로 받는다(기본값은 server.constants 정본).
// 토큰은 프론트에 두지 않고 프록시가 요청마다 주입한다(자격 파일과 같은 환경 변수 경로).
const CORE_SERVER = process.env.SNAP_CORE_SERVER ?? CORE_SERVER_DEFAULT;
const CORE_TOKEN = process.env.SNAP_SERVER_TOKEN ?? "";
const proxyToCore = {
  target: CORE_SERVER,
  changeOrigin: true,
  headers: {
    ...(CORE_TOKEN ? { Authorization: `Bearer ${CORE_TOKEN}` } : {}),
    'Access-Control-Allow-Origin': '*',
    'Access-Control-Allow-Methods': 'GET, POST, PUT, DELETE, OPTIONS',
    'Access-Control-Allow-Headers': 'Content-Type, Authorization',
  },
} as const;

// 터미널 WebSocket 업그레이드는 쿼리 토큰 인증만 받으므로 프록시가 업그레이드 URL에 토큰을 붙임.
const withTerminalToken = (path: string): string => {
  if (CORE_TOKEN.length === 0 || path.includes(`${TERMINAL_TOKEN_QUERY}=`)) return path;
  const [base, search] = path.split("?");
  const tokenQuery = `${TERMINAL_TOKEN_QUERY}=${encodeURIComponent(CORE_TOKEN)}`;
  return search ? `${base}?${tokenQuery}&${search}` : `${base}?${tokenQuery}`;
};

export default defineConfig({
  plugins: [tailwindcss(), solid()],
  clearScreen: false,
  server: {
    port: 55345,
    strictPort: true,
    proxy: {
      "/sessions": proxyToCore,
      "/session": proxyToCore,
      "/settings": proxyToCore,
      "/models": proxyToCore,
      "/workspace": proxyToCore,
      "/approval": proxyToCore,
      "/approvals": proxyToCore,
      "/files": proxyToCore,
      "/diff": proxyToCore,
      "/comments": proxyToCore,
      "/terminals": { ...proxyToCore, ws: true, rewrite: withTerminalToken },
    },
  },
  build: {
    target: "es2022",
    outDir: "dist",
  },
});