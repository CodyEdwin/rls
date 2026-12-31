//! Minimal libc bindings (stdio is already linked): terminal width via
//! `ioctl(TIOCGWINSZ)` and local time via `localtime_r`.

use std::ffi::c_int;

#[repr(C)]
struct Winsize {
    ws_row: u16,
    ws_col: u16,
    ws_xpixel: u16,
    ws_ypixel: u16,
}

#[repr(C)]
struct Tm {
    tm_sec: c_int,
    tm_min: c_int,
    tm_hour: c_int,
    tm_mday: c_int,
    tm_mon: c_int,
    tm_year: c_int,
    tm_wday: c_int,
    tm_yday: c_int,
    tm_isdst: c_int,
    tm_gmtoff: i64,
    tm_zone: *const i8,
}

extern "C" {
    fn ioctl(fd: c_int, request: u64, ...) -> c_int;
    fn localtime_r(timep: *const i64, result: *mut Tm) -> *mut Tm;
}

const STDOUT_FD: c_int = 1;
const TIOCGWINSZ: u64 = 0x5413;

/// Query the terminal width of stdout, if it is a terminal.
pub fn terminal_columns() -> Option<usize> {
    let mut ws = Winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    // SAFETY: `ws` is a valid writable Winsize for TIOCGWINSZ.
    let rc = unsafe { ioctl(STDOUT_FD, TIOCGWINSZ, &mut ws as *mut Winsize) };
    if rc == 0 && ws.ws_col > 0 {
        Some(ws.ws_col as usize)
    } else {
        None
    }
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Format an epoch timestamp as local `%b %d %H:%M`.
pub fn format_mtime(epoch: i64) -> String {
    let mut tm = Tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 1,
        tm_mon: 0,
        tm_year: 70,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: std::ptr::null(),
    };
    // SAFETY: `epoch` and `tm` are valid pointers and live for the call.
    let result = unsafe { localtime_r(&epoch, &mut tm as *mut Tm) };
    if result.is_null() {
        return "?".to_string();
    }
    let month = MONTHS
        .get(tm.tm_mon.clamp(0, 11) as usize)
        .copied()
        .unwrap_or("???");
    format!(
        "{} {:02} {:02}:{:02}",
        month, tm.tm_mday, tm.tm_hour, tm.tm_min
    )
}
