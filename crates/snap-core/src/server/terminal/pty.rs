//! PTY 세션 수명. 기본 쉘 프로세스를 만들고 입력·출력·크기를 전달하며 끝날 때 프로세스를 정리함.

use std::io;
use std::io::Read;
use std::io::Write;

use portable_pty::PtySize;
use portable_pty::native_pty_system;

use crate::server::terminal::shell::default_shell;
use crate::server::terminal::spawn::send_spawn_report;

/// 기본 터미널 열 수. 80칸.
pub const DEFAULT_COLS: u16 = 80;

/// 기본 터미널 행 수. 24줄.
pub const DEFAULT_ROWS: u16 = 24;

/// 쉘 프로세스와 입출력 창구를 한자리에 모은 세션. 드롭되면 프로세스를 함께 끝냄.
pub struct PtySession {
    child: Box<dyn portable_pty::Child + Send + Sync>,
    writer: Box<dyn Write + Send>,
    master: Box<dyn portable_pty::MasterPty + Send>,
}

impl PtySession {
    /// 기본 쉘로 80x24 PTY를 만듦.
    pub fn spawn() -> io::Result<Self> {
        Self::spawn_in(None)
    }

    /// 지정 작업 폴더(`cwd`)에서 기본 쉘로 80x24 PTY를 만듦.
    pub fn spawn_in(cwd: Option<&std::path::Path>) -> io::Result<Self> {
        let pty_system = native_pty_system();
        let pair = pty_system
            .openpty(PtySize {
                rows: DEFAULT_ROWS,
                cols: DEFAULT_COLS,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(passthrough_io_error)?;
        let mut cmd = portable_pty::CommandBuilder::new(default_shell());
        if let Some(dir) = cwd
            && dir.is_dir()
        {
            cmd.cwd(dir);
        }
        let child = pair
            .slave
            .spawn_command(cmd)
            .map_err(passthrough_io_error)?;
        let writer = pair.master.take_writer().map_err(passthrough_io_error)?;
        let writer = send_spawn_report(writer)?;
        Ok(Self {
            child,
            writer,
            master: pair.master,
        })
    }

    /// 출력 읽기 창구를 뺌. 호출부가 블로킹 스레드에서 읽어 전달함.
    pub fn reader(&self) -> io::Result<Box<dyn Read + Send>> {
        self.master.try_clone_reader().map_err(passthrough_io_error)
    }

    /// 입력 문자열을 쉘 프로세스에 보냄.
    pub fn write_input(&mut self, data: &str) -> io::Result<()> {
        self.writer.write_all(data.as_bytes())?;
        self.writer.flush()
    }

    /// PTY 크기를 바꿈. 프론트 리사이즈 명령이 부름.
    pub fn resize(&self, cols: u16, rows: u16) -> io::Result<()> {
        self.master
            .resize(PtySize {
                rows,
                cols,
                pixel_width: 0,
                pixel_height: 0,
            })
            .map_err(passthrough_io_error)
    }

    /// 쉘 프로세스를 끝내고 종료 상태를 수거해 좀비 프로세스를 막음.
    pub fn kill(&mut self) {
        let _ = self.child.kill();
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.wait();
        }
    }
}

impl Drop for PtySession {
    fn drop(&mut self) {
        // 연결이 끊기거나 서버가 내려가도 고아 프로세스를 남기지 않음.
        self.kill();
    }
}

/// 외부 PTY 오류를 원문 그대로 io 오류로 감쌈. 실패를 숨기지 않음.
fn passthrough_io_error(error: impl std::fmt::Display) -> io::Error {
    io::Error::other(error.to_string())
}
