import { defineConfig, devices } from "@playwright/test";
import { UI_DEV_PORT } from "./src/constants/server.constants.ts";

/**
 * E2E 테스트 설정.
 * - 로컬 개발 서버(UI_DEV_PORT)에 연결
 * - Chromium만 사용 (리소스 절약)
 */
export default defineConfig({
  testDir: "./e2e",
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 2 : 0,
  workers: process.env.CI ? 1 : undefined,
  reporter: "html",
  use: {
    baseURL: `http://localhost:${UI_DEV_PORT}`,
    trace: "on-first-retry",
    // 앱 로케일이 navigator.language로 고르므로 시험 기대값(한국어 문구)에 맞춰 고정.
    locale: "ko-KR",
  },
  projects: [
    {
      name: "chromium",
      use: { ...devices["Desktop Chrome"] },
    },
  ],
});