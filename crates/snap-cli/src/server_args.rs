//! `server` 서브명령 인자 파싱. 플래그 없는 진입 한 칸만 뽑음.

/// 서버 진입 서브명령 이름.
pub const SERVER_SUBCOMMAND: &str = "server";

/// `server` 서브명령과 뒤에 오는 인자를 확인함. 다른 서브명령·여분 인자는 거부.
pub fn parse_server_args(args: &[String]) -> Option<()> {
    let mut rest = args.iter();
    if rest.next()?.as_str() != SERVER_SUBCOMMAND {
        return None;
    }
    rest.next().is_none().then_some(())
}
