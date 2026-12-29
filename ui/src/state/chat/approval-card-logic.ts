// 승인 카드 순수 로직. kind 판별, 로케일 라벨 분기, 포커스 트랩 및 키 동작 계산.
import type { LocaleText } from "../../constants/locale/types.ts";
import type {
  ApprovalCardState,
  ApprovalKeyAction,
  ApprovalKindLabels,
} from "../../types/tool-card.types.ts";

const COMMAND_BADGE_CLASS = "border-warning/40 bg-warning/15 text-warning";
const WRITE_BADGE_CLASS = "border-info/40 bg-info/15 text-info";
const EDIT_BADGE_CLASS = "border-success/40 bg-success/15 text-success";
const DEFAULT_BADGE_CLASS = "border-line bg-surface text-ink-soft";

// 설명 문구에서 정본 승인 kind 추출(도구·계획·질문·비밀 4계열 분기, 결정 90).
export const approvalKindOf = (text: string): ApprovalCardState["kind"] => {
  if (text.includes("secret") || text.includes(".env")) return "secret";
  if (text.includes("ask_user") || text.includes("question")) return "question";
  if (text.includes("plan")) return "plan";
  if (text.includes("file-write")) return "file-write";
  if (text.includes("file-edit")) return "file-edit";
  if (text.includes("command-run")) return "command-run";
  return "command-run";
};

// 승인 kind별 제목·배지 로케일 문구와 배지 클래스 반환.
export const approvalKindLabels = (kind: string, t: LocaleText): ApprovalKindLabels => {
  switch (kind) {
    case "command-run":
      return {
        title: t.APPROVAL_KIND_COMMAND,
        badge: t.APPROVAL_BADGE_COMMAND,
        badgeClass: COMMAND_BADGE_CLASS,
      };
    case "file-write":
      return {
        title: t.APPROVAL_KIND_WRITE,
        badge: t.APPROVAL_BADGE_WRITE,
        badgeClass: WRITE_BADGE_CLASS,
      };
    case "file-edit":
      return {
        title: t.APPROVAL_KIND_EDIT,
        badge: t.APPROVAL_BADGE_EDIT,
        badgeClass: EDIT_BADGE_CLASS,
      };
    case "plan":
      return {
        title: t.APPROVAL_KIND_PLAN,
        badge: t.MODE_PLAN,
        badgeClass: WRITE_BADGE_CLASS,
      };
    case "question":
      return {
        title: t.APPROVAL_KIND_QUESTION,
        badge: "?",
        badgeClass: EDIT_BADGE_CLASS,
      };
    case "secret":
      return {
        title: t.APPROVAL_KIND_SECRET,
        badge: "!",
        badgeClass: COMMAND_BADGE_CLASS,
      };
    default:
      return {
        title: t.APPROVAL_KIND_DEFAULT,
        badge: t.APPROVAL_BADGE_DEFAULT,
        badgeClass: DEFAULT_BADGE_CLASS,
      };
  }
};

// 대기 카드 키보드 입력에 따른 처리 동작 결정.
export const decideApprovalKeyAction = (
  key: string,
  state: ApprovalCardState["state"],
  shiftKey: boolean,
): ApprovalKeyAction => {
  if (state !== "pending") return "none";
  if (key === "Escape") return "reject";
  if (key === "Tab") return shiftKey ? "trap-prev" : "trap-next";
  return "none";
};

// 포커스 트랩 안에서 Tab/Shift+Tab 다음 인덱스 계산.
export const nextFocusIndex = (
  currentIndex: number,
  count: number,
  shiftKey: boolean,
): number => {
  if (count <= 0) return -1;
  if (currentIndex < 0 || currentIndex >= count) return shiftKey ? count - 1 : 0;
  return shiftKey ? (currentIndex - 1 + count) % count : (currentIndex + 1) % count;
};

const UNSAFE_PATTERN_RE = /(&&|\|\||[;|`]|\$\(|sk-[A-Za-z0-9]|Bearer\s|PASSWORD=|\.env\b)/i;

// 셸 체이닝·비밀 조각이 포함된 명령은 영속 패턴 저장을 금지한다(결정 111).
export const isPatternPersistAllowed = (description: string): boolean =>
  description.trim().length > 0 && !UNSAFE_PATTERN_RE.test(description);
