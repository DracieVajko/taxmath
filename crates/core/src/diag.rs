//! Jednoduché logovanie do súboru a zachytenie paník.
//!
//! Bez externých závislostí: úrovne, čas, rotácia súboru a posledné záznamy
//! pre obrazovku Diagnostika.

use chrono::Local;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// Maximálna veľkosť logu, po ktorej sa starý súbor presunie na `.1`.
const MAX_BYTES: u64 = 5 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl Level {
    pub const ALL: [Level; 5] = [Level::Error, Level::Warn, Level::Info, Level::Debug, Level::Trace];

    pub fn parse(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "error" => Level::Error,
            "warn" | "warning" => Level::Warn,
            "debug" => Level::Debug,
            "trace" => Level::Trace,
            _ => Level::Info,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Level::Error => "error",
            Level::Warn => "warn",
            Level::Info => "info",
            Level::Debug => "debug",
            Level::Trace => "trace",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Level::Error => "Error",
            Level::Warn => "Warning",
            Level::Info => "Info",
            Level::Debug => "Debug",
            Level::Trace => "Trace",
        }
    }

    fn tag(self) -> &'static str {
        match self {
            Level::Error => "ERROR",
            Level::Warn => "WARN",
            Level::Info => "INFO",
            Level::Debug => "DEBUG",
            Level::Trace => "TRACE",
        }
    }
}

struct Logger {
    level: Level,
    file: Option<File>,
    path: Option<PathBuf>,
    stderr: bool,
}

static LOGGER: OnceLock<Mutex<Logger>> = OnceLock::new();

fn logger() -> &'static Mutex<Logger> {
    LOGGER.get_or_init(|| Mutex::new(Logger { level: Level::Info, file: None, path: None, stderr: false }))
}

/// Log patrí k dátam aplikácie; pracovný priečinok môže byť hocikde, aj bez práva zápisu.
pub fn default_log_path() -> Option<PathBuf> {
    Some(crate::integration::data_dir().join("logs").join("taxmath.log"))
}

/// Domovský priečinok obsahuje meno používateľa, do textu na zdieľanie nepatrí.
fn hide_home(text: &str) -> String {
    ["USERPROFILE", "HOME"]
        .iter()
        .filter_map(|key| std::env::var(key).ok())
        .filter(|home| home.len() > 3)
        .fold(text.to_owned(), |text, home| text.replace(&home, "~"))
}

/// Otvorí log. Keď je `path` `None`, použije sa predvolený priečinok.
pub fn init(level: Level, path: Option<PathBuf>, stderr: bool) {
    let path = path.or_else(default_log_path);
    let file = path.as_ref().and_then(|path| open_log(path).ok());
    let mut logger = logger().lock().unwrap_or_else(|poison| poison.into_inner());
    logger.level = level;
    logger.file = file;
    logger.path = path;
    logger.stderr = stderr;
    drop(logger);
    write(Level::Info, "Spustenie aplikácie TaxMath");
}

fn open_log(path: &Path) -> std::io::Result<File> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    if path.metadata().map(|meta| meta.len()).unwrap_or(0) > MAX_BYTES {
        let old = path.with_extension("log.1");
        let _ = std::fs::remove_file(&old);
        let _ = std::fs::rename(path, &old);
    }
    OpenOptions::new().create(true).append(true).open(path)
}

pub fn set_level(level: Level) {
    logger().lock().unwrap_or_else(|poison| poison.into_inner()).level = level;
}

pub fn level() -> Level {
    logger().lock().unwrap_or_else(|poison| poison.into_inner()).level
}

pub fn path() -> Option<PathBuf> {
    logger().lock().unwrap_or_else(|poison| poison.into_inner()).path.clone()
}

pub fn enabled(level: Level) -> bool {
    level <= logger().lock().unwrap_or_else(|poison| poison.into_inner()).level
}

/// Zapíše riadok, ak je úroveň povolená.
pub fn write(level: Level, message: &str) {
    let mut logger = logger().lock().unwrap_or_else(|poison| poison.into_inner());
    if level > logger.level {
        return;
    }
    let stamp = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
    let line = format!("{stamp} {:<5} {message}", level.tag());
    if logger.stderr {
        eprintln!("{line}");
    }
    if let Some(file) = &mut logger.file {
        let _ = writeln!(file, "{line}");
        let _ = file.flush();
    }
}

/// Posledné riadky logu pre obrazovku Diagnostika.
pub fn recent(limit: usize) -> Vec<String> {
    let Some(path) = path() else { return Vec::new() };
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(limit)..].iter().map(|line| (*line).to_owned()).collect()
}

/// Zhrnutie prostredia pre kopírovanie do podpory.
pub fn diagnostics() -> String {
    let mut text = format!(
        "TaxMath {}\nOS: {} {}\nÚroveň logu: {}\nLog: {}\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        level().code(),
        path().map(|path| path.display().to_string()).unwrap_or_else(|| "(bez súboru)".into()),
    );
    text.push_str("\nPosledné záznamy:\n");
    for line in recent(200) {
        text.push_str(&line);
        text.push('\n');
    }
    hide_home(&text)
}

/// Zapíše paniku do logu a nechá prejsť pôvodný hook (výpis do konzoly).
pub fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let location = info
            .location()
            .map(|location| format!("{}:{}", location.file(), location.line()))
            .unwrap_or_else(|| "neznáme miesto".into());
        let backtrace = std::backtrace::Backtrace::force_capture();
        write(Level::Error, &format!("PANIKA na {location}: {info}\n{backtrace}"));
        previous(info);
    }));
}

#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => { $crate::diag::write($crate::diag::Level::Error, &format!($($arg)*)) };
}

#[macro_export]
macro_rules! log_warn {
    ($($arg:tt)*) => { $crate::diag::write($crate::diag::Level::Warn, &format!($($arg)*)) };
}

#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => { $crate::diag::write($crate::diag::Level::Info, &format!($($arg)*)) };
}

#[macro_export]
macro_rules! log_debug {
    ($($arg:tt)*) => { $crate::diag::write($crate::diag::Level::Debug, &format!($($arg)*)) };
}
