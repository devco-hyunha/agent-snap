// 변경사항 탭 상수. 서버 정본과 같은 라우트 경로를 한곳에 둔다.
// diff 조회 라우트 경로. 서버 consts 정본과 같은 문자열.
export const DIFF_API_PATH = "/diff";

// 코멘트 등록·조회 라우트 경로. 서버 consts 정본과 같은 문자열.
export const COMMENTS_API_PATH = "/comments";

// 파일별 표시 줄 수 상한. 초과분은 "접힘"으로 밝히고 더 보기로 펼친다.
export const DIFF_MAX_LINES_PER_FILE = 400;