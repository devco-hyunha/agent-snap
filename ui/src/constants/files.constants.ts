// 파일 탭 상수. 서버 정본 라우트 경로와 확장자→언어 매핑을 한곳에 둠.
export const FILES_API_PATH = "/files";

export const FILE_EXT_TO_LANG: Record<string, string> = {
  rs: "rust",
  ts: "typescript",
  tsx: "typescript",
  js: "javascript",
  jsx: "javascript",
  mjs: "javascript",
  json: "json",
  jsonc: "json",
  css: "css",
  html: "xml",
  xml: "xml",
  md: "markdown",
  sh: "bash",
  bash: "bash",
  py: "python",
  toml: "ini",
  yaml: "yaml",
  yml: "yaml",
};
