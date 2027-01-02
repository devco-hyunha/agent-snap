//! `ui` 서브명령 인자 파싱. 선택 작업 폴더 경로 원문만 추출.

/// `ui` 서브명령과 선택 작업 폴더 경로 하나를 추출. 형식이 맞지 않으면 없음.
pub fn parse_ui_args(args: &[String]) -> Option<Option<String>> {
    let mut rest = args.iter();
    if rest.next()?.as_str() != "ui" {
        return None;
    }
    let first = rest.next();
    if rest.next().is_some() {
        return None;
    }
    if let Some(arg) = first
        && arg.starts_with('-')
    {
        return None;
    }
    Some(first.cloned())
}
