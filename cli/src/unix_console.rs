use super::*;
pub fn size() -> libc::winsize {
    let mut win: libc::winsize = unsafe { std::mem::zeroed() };
    unsafe {
        libc::ioctl(1, libc::TIOCGWINSZ, &mut win);
    }
    // Fresh pseudo terminals can report zero until the first resize.
    if win.ws_col == 0 {
        win.ws_col = 80;
    }
    if win.ws_row == 0 {
        win.ws_row = 24;
    }
    win
}
pub struct Terminal(libc::termios);
impl Terminal {
    pub fn enter() -> Res<Self> {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err(exit("Chạy afk trong Terminal."));
        }
        // SAFETY: initialized termios is restored on every exit from the loop.
        let original = unsafe {
            let mut attr = std::mem::zeroed();
            if libc::tcgetattr(0, &mut attr) != 0 {
                return Err(error(io::Error::last_os_error()));
            }
            let old = attr;
            attr.c_lflag &= !(libc::ICANON | libc::ECHO);
            attr.c_cc[libc::VMIN] = 1;
            attr.c_cc[libc::VTIME] = 0;
            for sig in [libc::SIGTERM, libc::SIGHUP, libc::SIGINT] {
                libc::signal(sig, stop as *const () as libc::sighandler_t);
            }
            if libc::tcsetattr(0, libc::TCSANOW, &attr) != 0 {
                return Err(error(io::Error::last_os_error()));
            }
            old
        };
        let guard = Self(original);
        write("\x1b[?1049h\x1b[?25l\x1b[?7l\x1b[?1000h\x1b[?1006h")?;
        Ok(guard)
    }
}
impl Drop for Terminal {
    fn drop(&mut self) {
        unsafe {
            libc::tcsetattr(0, libc::TCSADRAIN, &self.0);
        }
        let _ = write("\x1b[0m\x1b[?1006l\x1b[?1000l\x1b[?7h\x1b[?25h\x1b[?1049l");
    }
}
pub(super) fn byte(ms: i32) -> Option<u8> {
    let mut fd = libc::pollfd {
        fd: 0,
        events: libc::POLLIN,
        revents: 0,
    };
    let mut buf = [0u8];
    if unsafe { libc::poll(&mut fd, 1, ms) } <= 0 {
        return None;
    }
    if unsafe { libc::read(0, buf.as_mut_ptr().cast(), 1) } != 1 {
        return Some(3);
    }
    Some(buf[0])
}
