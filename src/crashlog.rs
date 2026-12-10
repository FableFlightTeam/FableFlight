//! the run's log and crash reports, kept on disk so a crash leaves a trace.
//! game.log is this run's log, crash.log gathers every panic with its backtrace.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};

static LOG: OnceLock<parking_lot::Mutex<File>> = OnceLock::new();
// Lock-free breadcrumb of the active startup/compile stage so native crash
// handlers (Windows SEH) and panic hooks can report it without taking a lock.
static STAGE_PTR: AtomicPtr<u8> = AtomicPtr::new(std::ptr::null_mut());
static STAGE_LEN: AtomicUsize = AtomicUsize::new(0);

/// Scoped breadcrumb for the current operation (e.g. a shader pipeline name).
pub struct StageGuard {
    prev_ptr: *mut u8,
    prev_len: usize,
}

impl StageGuard {
    pub fn new(stage: &'static str) -> Self {
        let prev_len = STAGE_LEN.swap(0, Ordering::AcqRel);
        let prev_ptr = STAGE_PTR.swap(stage.as_ptr() as *mut u8, Ordering::AcqRel);
        STAGE_LEN.store(stage.len(), Ordering::Release);
        Self { prev_ptr, prev_len }
    }
}

impl Drop for StageGuard {
    fn drop(&mut self) {
        STAGE_LEN.store(0, Ordering::Release);
        STAGE_PTR.store(self.prev_ptr, Ordering::Release);
        STAGE_LEN.store(self.prev_len, Ordering::Release);
    }
}

/// Returns the active stage breadcrumb, if any.
pub fn current_stage() -> Option<&'static str> {
    let len = STAGE_LEN.load(Ordering::Acquire);
    if len == 0 {
        return None;
    }
    let ptr = STAGE_PTR.load(Ordering::Acquire);
    if ptr.is_null() {
        return None;
    }
    // SAFETY: `ptr` and `len` only ever come from `&'static str` in `StageGuard::new`.
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    std::str::from_utf8(bytes).ok()
}

/// the folder both files live in.
pub fn dir() -> PathBuf {
    dirs::cache_dir().unwrap_or_else(std::env::temp_dir).join("fablegame")
}

/// where panics are written.
pub fn crash_path() -> PathBuf {
    dir().join("crash.log")
}

/// log lines go to stderr and to game.log.
struct Tee;

impl Write for Tee {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let mut err = std::io::stderr();
        let _ = err.write_all(buf);
        let _ = err.flush();
        if let Some(f) = LOG.get() {
            let _ = f.lock().write_all(buf);
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        if let Some(f) = LOG.get() {
            let _ = f.lock().flush();
        }
        std::io::stderr().flush()
    }
}

/// starts the logger and the panic hook.
pub fn init() {
    let d = dir();
    let _ = std::fs::create_dir_all(&d);
    if let Ok(f) = File::create(d.join("game.log")) {
        let _ = LOG.set(parking_lot::Mutex::new(f));
    }
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn,fablegame=info")).target(env_logger::Target::Pipe(Box::new(Tee))).init();
    #[cfg(windows)]
    windows_seh::install();
    log::info!("fablegame {} on {} {}", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH);
    std::panic::set_hook(Box::new(|info| {
        let thread = std::thread::current();
        let name = thread.name().unwrap_or("unnamed").to_string();
        let msg = info.payload().downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| info.payload().downcast_ref::<String>().cloned()).unwrap_or_else(|| "(no message)".into());
        let at = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let stage = current_stage().map(|s| format!(" during '{s}'")).unwrap_or_default();
        let bt = std::backtrace::Backtrace::force_capture();
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let report = format!("panic in thread '{name}' at {at}{stage}: {msg}\nunix time {secs}, fablegame {}\n{bt}\n", env!("CARGO_PKG_VERSION"));
        log::error!("panic in thread '{name}' at {at}{stage}: {msg} (backtrace in {})", crash_path().display());
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(crash_path()) {
            let _ = writeln!(f, "{report}");
        }
        eprintln!("{report}");
    }));
}

/// logs why the game is closing.
pub fn exit(reason: &str) {
    log::info!("exit: {reason}");
    if let Some(f) = LOG.get() {
        let _ = f.lock().flush();
    }
}

/// Unhandled native exception handler on Windows: records faulting DLL, offset,
/// exception details, and the active stage breadcrumb before the process exits.
#[cfg(windows)]
mod windows_seh {
    use super::{LOG, crash_path, current_stage};
    use std::ffi::c_void;
    use std::fs::OpenOptions;
    use std::io::Write;

    const EXCEPTION_CONTINUE_SEARCH: i32 = 0;
    const GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT: u32 = 0x0000_0002;
    const GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS: u32 = 0x0000_0004;

    #[repr(C)]
    struct ExceptionRecord {
        exception_code: u32,
        exception_flags: u32,
        exception_record: *const ExceptionRecord,
        exception_address: *const c_void,
        number_parameters: u32,
        exception_information: [usize; 15],
    }

    #[repr(C)]
    struct ExceptionPointers {
        exception_record: *const ExceptionRecord,
        context_record: *const c_void,
    }

    type UnhandledExceptionFilter = unsafe extern "system" fn(*const ExceptionPointers) -> i32;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetUnhandledExceptionFilter(filter: Option<UnhandledExceptionFilter>) -> *const c_void;
        fn GetModuleHandleExW(dw_flags: u32, lp_module_name: *const c_void, ph_module: *mut *mut c_void) -> i32;
        fn GetModuleFileNameW(h_module: *mut c_void, lp_filename: *mut u16, n_size: u32) -> u32;
    }

    pub fn install() {
        unsafe {
            SetUnhandledExceptionFilter(Some(handler));
        }
    }

    fn code_name(code: u32) -> &'static str {
        match code {
            0xC000_0005 => "STATUS_ACCESS_VIOLATION",
            0xC000_0006 => "STATUS_IN_PAGE_ERROR",
            0xC000_001D => "STATUS_ILLEGAL_INSTRUCTION",
            0xC000_008C => "STATUS_ARRAY_BOUNDS_EXCEEDED",
            0xC000_0094 => "STATUS_INTEGER_DIVIDE_BY_ZERO",
            0xC000_00FD => "STATUS_STACK_OVERFLOW",
            0xC000_0409 => "STATUS_STACK_BUFFER_OVERRUN",
            0xE06D_7363 => "MSVC_CPP_EXCEPTION",
            _ => "UNKNOWN_EXCEPTION",
        }
    }

    fn module_of(addr: *const c_void) -> Option<(String, usize)> {
        if addr.is_null() {
            return None;
        }
        let mut hmod: *mut c_void = std::ptr::null_mut();
        let ok = unsafe { GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, addr, &mut hmod) };
        if ok == 0 || hmod.is_null() {
            return None;
        }
        let mut buf = [0u16; 512];
        let n = unsafe { GetModuleFileNameW(hmod, buf.as_mut_ptr(), buf.len() as u32) } as usize;
        let full = if n > 0 && n <= buf.len() { String::from_utf16_lossy(&buf[..n]) } else { return None };
        let name = full.rsplit(['\\', '/']).next().unwrap_or(&full).to_string();
        let offset = (addr as usize).saturating_sub(hmod as usize);
        Some((name, offset))
    }

    unsafe extern "system" fn handler(info: *const ExceptionPointers) -> i32 {
        if info.is_null() {
            return EXCEPTION_CONTINUE_SEARCH;
        }
        let rec = unsafe { (*info).exception_record };
        if rec.is_null() {
            return EXCEPTION_CONTINUE_SEARCH;
        }
        let rec = unsafe { &*rec };
        let code = rec.exception_code;
        let addr = rec.exception_address;
        let access = if (code == 0xC000_0005 || code == 0xC000_0006) && rec.number_parameters >= 2 {
            let kind = match rec.exception_information[0] {
                0 => "read",
                1 => "write",
                8 => "execute",
                _ => "access",
            };
            format!(", {kind} at 0x{:016x}", rec.exception_information[1])
        } else {
            String::new()
        };
        let loc = match module_of(addr) {
            Some((m, off)) => format!("0x{:016x} ({m}+0x{off:x})", addr as usize),
            None => format!("0x{:016x}", addr as usize),
        };
        let stage = current_stage().map(|s| format!(" during '{s}'")).unwrap_or_default();
        let msg = format!("fatal exception 0x{code:08x} ({}{access}) at {loc}{stage}\n", code_name(code));

        let mut err = std::io::stderr();
        let _ = err.write_all(msg.as_bytes());
        let _ = err.flush();
        if let Some(f) = LOG.get() {
            if let Some(mut g) = f.try_lock() {
                let _ = g.write_all(msg.as_bytes());
                let _ = g.flush();
            }
        }
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(crash_path()) {
            let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            let _ = write!(f, "unix time {secs}, fablegame {}\n{msg}\n", env!("CARGO_PKG_VERSION"));
            let _ = f.flush();
        }
        EXCEPTION_CONTINUE_SEARCH
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_guard_nests_and_restores() {
        assert_eq!(current_stage(), None);
        {
            let _a = StageGuard::new("outer");
            assert_eq!(current_stage(), Some("outer"));
            {
                let _b = StageGuard::new("inner");
                assert_eq!(current_stage(), Some("inner"));
            }
            assert_eq!(current_stage(), Some("outer"));
        }
        assert_eq!(current_stage(), None);
    }
}
