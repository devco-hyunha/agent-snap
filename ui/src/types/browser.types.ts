// 브라우저 탭 타입. 로드 상태와 표시 모양만 두고 로직은 두지 않음.

// iframe 로드 상태. timeout은 상한 시간 안에 load가 오지 않은 상태.
export type BrowserLoadState = "idle" | "loading" | "loaded" | "timeout";

// 브라우저 탭 표시 모양. empty는 주소 미입력, blocked는 표시 불가 안내.
export type BrowserView = "empty" | "shown" | "blocked";