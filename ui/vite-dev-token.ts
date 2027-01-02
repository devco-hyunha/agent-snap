// 개발 프록시용 코어 서버 토큰 해석. 환경 변수 우선, 없으면 설정 폴더 credentials.jsonc 참조.
import { readFileSync } from "node:fs";
import { join } from "node:path";

const CONFIG_DIR_NAME = "snap";
const CREDENTIALS_FILE_NAME = "credentials.jsonc";
const AUTH_TOKEN_KEY = "server_token";

/** OS별 snap 설정 폴더 경로 계산. */
const resolveConfigDir = (): string => {
  const override = process.env.SNAP_CONFIG_DIR;
  if (override && override.length > 0) return override;
  if (process.platform === "win32") {
    const base = process.env.APPDATA || process.env.USERPROFILE || "";
    return join(base, CONFIG_DIR_NAME);
  }
  const xdg = process.env.XDG_CONFIG_HOME;
  const base = xdg && xdg.length > 0 ? xdg : join(process.env.HOME || "", ".config");
  return join(base, CONFIG_DIR_NAME);
};

/** 문자열 리터럴 밖의 JSONC 주석과 끝 쉼표 제거. */
const stripJsonc = (text: string): string => {
  let out = "";
  let inString = false;
  let escaped = false;
  for (let i = 0; i < text.length; i += 1) {
    const ch = text[i];
    const next = text[i + 1];
    if (inString) {
      out += ch;
      if (escaped) {
        escaped = false;
      } else if (ch === "\\") {
        escaped = true;
      } else if (ch === "\"") {
        inString = false;
      }
      continue;
    }
    if (ch === "\"") {
      inString = true;
      out += ch;
      continue;
    }
    if (ch === "/" && next === "/") {
      while (i + 1 < text.length && text[i + 1] !== "\n") i += 1;
      continue;
    }
    if (ch === "/" && next === "*") {
      i += 1;
      while (i + 1 < text.length && !(text[i] === "*" && text[i + 1] === "/")) i += 1;
      i += 1;
      continue;
    }
    out += ch;
  }
  return out.replace(/,\s*([}\]])/g, "$1");
};

/** 환경 변수 또는 credentials.jsonc에서 개발 프록시용 서버 토큰 조회. */
export const resolveCoreDevToken = (): string => {
  const fromEnv = process.env.SNAP_SERVER_TOKEN;
  if (fromEnv && fromEnv.length > 0) return fromEnv;
  try {
    const raw = readFileSync(join(resolveConfigDir(), CREDENTIALS_FILE_NAME), "utf8").replace(
      /^\uFEFF/,
      "",
    );
    const parsed: unknown = JSON.parse(stripJsonc(raw));
    if (typeof parsed !== "object" || parsed === null) return "";
    const token = (parsed as Record<string, unknown>)[AUTH_TOKEN_KEY];
    return typeof token === "string" ? token : "";
  } catch {
    return "";
  }
};
