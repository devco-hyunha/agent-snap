// UNIX 초 타임스탬프의 시:분 문자열 변환
export const formatTimestamp = (unixSec?: number): string => {
  if (!unixSec || unixSec <= 0) return "";
  const d = new Date(unixSec * 1000);
  const hh = String(d.getHours()).padStart(2, "0");
  const mm = String(d.getMinutes()).padStart(2, "0");
  return `${hh}:${mm}`;
};
