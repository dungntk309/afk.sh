//! Windows Terminal translates keys and mouse events to the same VT sequences as Unix.
use super::*;
use windows_sys::Win32::{Foundation::HANDLE, System::Console::*};

pub struct Size {
    pub ws_col: u16,
    pub ws_row: u16,
    pub ws_xpixel: u16,
    pub ws_ypixel: u16,
}
pub fn size() -> Size {
    let mut size = Size {
        ws_col: 80,
        ws_row: 24,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: the console fills the caller-owned structure on success.
    unsafe {
        let mut info = std::mem::zeroed::<CONSOLE_SCREEN_BUFFER_INFO>();
        if GetConsoleScreenBufferInfo(GetStdHandle(STD_OUTPUT_HANDLE), &mut info) != 0 {
            let r = info.srWindow;
            size.ws_col = (r.Right - r.Left + 1) as u16;
            size.ws_row = (r.Bottom - r.Top + 1) as u16;
        }
    }
    size
}

struct Mode(HANDLE, u32);
impl Mode {
    fn set(which: u32, add: u32, remove: u32) -> Res<Self> {
        // SAFETY: these handles are borrowed for the duration of the terminal session.
        unsafe {
            let h = GetStdHandle(which);
            let mut old = 0;
            if GetConsoleMode(h, &mut old) == 0 || SetConsoleMode(h, (old | add) & !remove) == 0 {
                return Err(error(io::Error::last_os_error()));
            }
            Ok(Self(h, old))
        }
    }
}
impl Drop for Mode {
    fn drop(&mut self) {
        unsafe {
            SetConsoleMode(self.0, self.1);
        }
    }
}
pub struct Terminal {
    _input: Mode,
    _output: Mode,
}
impl Terminal {
    pub fn enter() -> Res<Self> {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err(exit("Chạy afk trong Terminal."));
        }
        let guard = Self {
            _input: Mode::set(
                STD_INPUT_HANDLE,
                ENABLE_VIRTUAL_TERMINAL_INPUT | ENABLE_EXTENDED_FLAGS,
                ENABLE_ECHO_INPUT
                    | ENABLE_LINE_INPUT
                    | ENABLE_PROCESSED_INPUT
                    | ENABLE_QUICK_EDIT_MODE,
            )?,
            _output: Mode::set(
                STD_OUTPUT_HANDLE,
                ENABLE_VIRTUAL_TERMINAL_PROCESSING | ENABLE_PROCESSED_OUTPUT,
                0,
            )?,
        };
        write("\x1b[?1049h\x1b[?25l\x1b[?7l\x1b[?1000h\x1b[?1006h")?;
        Ok(guard)
    }
}
impl Drop for Terminal {
    fn drop(&mut self) {
        let _ = write("\x1b[0m\x1b[?1006l\x1b[?1000l\x1b[?7h\x1b[?25h\x1b[?1049l");
    }
}
// Waiting on a console handle can wake on resize events. Keep blocking reads
// off the frame loop and apply the escape-sequence timeout to actual bytes.
pub(super) fn byte(ms: i32) -> Option<u8> {
    use std::io::Read;
    thread_local! {
        static INPUT:mpsc::Receiver<u8>={
            let (tx,rx)=mpsc::sync_channel(512);
            std::thread::spawn(move||{
                for b in io::stdin().lock().bytes(){
                    let Ok(b)=b else { break };
                    if tx.send(b).is_err(){break}
                }
            });
            rx
        };
    }
    INPUT.with(
        |rx| match rx.recv_timeout(Duration::from_millis(ms.max(0) as u64)) {
            Ok(b) => Some(b),
            Err(mpsc::RecvTimeoutError::Timeout) => None,
            Err(_) => Some(3),
        },
    )
}
