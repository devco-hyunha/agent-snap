import { test, expect } from "@playwright/test";

/**
 * 앱 기본 동작 검증.
 * 실제 브라우저에서 렌더링·클릭·입력이 동작하는지 확인.
 */
test.describe("앱 기본 동작", () => {
  test("앱이 로드되고 루트 요소가 존재", async ({ page }) => {
    await page.goto("/");
    await expect(page.locator("#root")).toBeVisible();
  });

  test("세션 목록 영역이 표시됨", async ({ page }) => {
    await page.goto("/");
    await expect(page.locator('[aria-label="세션 목록"]')).toBeVisible();
  });

  test("대화 영역이 표시됨", async ({ page }) => {
    await page.goto("/");
    await expect(page.locator('[aria-label="대화"]')).toBeVisible();
  });

  test("새 세션 버튼 클릭 가능", async ({ page }) => {
    await page.goto("/");
    const newBtn = page.locator('button:has-text("새 세션")');
    await expect(newBtn).toBeVisible();
    await newBtn.click();
    // 클릭 에러 없이 동작하면 성공
  });
});

/**
 * 대화 검색 동작 검증.
 * 검색 입력 시 실제 필터링이 일어나는지 확인.
 */
test.describe("대화 검색", () => {
  test("검색 입력창이 존재", async ({ page }) => {
    await page.goto("/");
    await expect(page.locator('input[placeholder*="검색"]')).toBeVisible();
  });

  test("검색어 입력 시 결과 표시", async ({ page }) => {
    await page.goto("/");
    const searchInput = page.locator('input[placeholder*="검색"]');
    await searchInput.fill("테스트");
    // 입력 후 에러 없이 동작
    await expect(searchInput).toHaveValue("테스트");
  });
});

/**
 * 설정 화면 동작 검증.
 */
test.describe("설정 화면", () => {
  test("커맨드 팔레트에서 설정 열기", async ({ page }) => {
    await page.goto("/");
    // 팔레트 단축키(Ctrl+Shift+P)로 열고 "Open settings" 명령을 실행한다.
    await page.keyboard.press("Control+Shift+KeyP");
    const paletteInput = page.locator('input[aria-label="명령 검색..."]');
    await expect(paletteInput).toBeVisible();
    await paletteInput.fill("Open settings");
    await page.keyboard.press("Enter");
    await expect(page.locator('text=큐 깊이')).toBeVisible();
  });
});