//! Protokolle (Phase 38): `logs/se-designer.log` (Programm) und `logs/mcp.log` (Aufrufe von KI-Programmen, Ziel
//! „mcp“), beide zusätzlich auf stderr. Abstürze (Panics) landen als `logs/absturz-<Zeit>.log`. Ordner: Datenordner
//! von SE Designer, im Testmodus `$SE_TEST_DIR/logs`. Die Dateilogik steckt in `se_core::diag`.

use se_core::diag;
use std::path::PathBuf;
use std::sync::Mutex;

pub const APP_LOG: &str = "se-designer.log";
pub const MCP_LOG: &str = "mcp.log";
pub const CRASH_PREFIX: &str = "absturz-";

pub fn logs_dir() -> PathBuf {
    std::env::var_os("SE_TEST_DIR").map(PathBuf::from).filter(|p| p.is_dir())
        .or_else(crate::appdirs::data_dir)
        .unwrap_or_else(|| std::env::temp_dir().join(crate::appdirs::ID))
        .join("logs")
}

pub fn now() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f").to_string()
}

/// Betriebssystem für Kopfzeilen und Berichte, z. B. „Ubuntu 24.04.1 LTS (linux x86_64)“
pub fn system() -> String {
    let arch = format!("{} {}", std::env::consts::OS, std::env::consts::ARCH);
    let pretty = std::fs::read_to_string("/etc/os-release").ok().and_then(|s| {
        s.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=").map(|v| v.trim_matches('"').to_string()))
    });
    match pretty {
        Some(p) => format!("{p} ({arch})"),
        None => arch,
    }
}

struct Logger {
    dir: PathBuf,
    lock: Mutex<()>,
}

impl log::Log for Logger {
    fn enabled(&self, m: &log::Metadata) -> bool {
        let t = m.target();
        let ours = t.starts_with("se_") || t == "mcp" || t == "ui";
        m.level() <= if ours { log::Level::Info } else { log::Level::Warn }
    }

    fn log(&self, r: &log::Record) {
        if !self.enabled(r.metadata()) {
            return;
        }
        let line = diag::format_line(&now(), r.level().as_str(), r.target(), &r.args().to_string());
        // nicht eprint!: ohne Konsole (Windows-Release) darf das Schreiben scheitern
        let _ = std::io::Write::write_all(&mut std::io::stderr(), line.as_bytes());
        let file = self.dir.join(if r.target() == "mcp" { MCP_LOG } else { APP_LOG });
        let _g = self.lock.lock();
        let _ = diag::append_rotating(&file, &line, diag::MAX_LOG_BYTES);
    }

    fn flush(&self) {}
}

/// Protokoll und Absturzbericht einrichten; `mode` steht in der Startzeile („App“, „MCP (stdio)“)
pub fn init(mode: &str) {
    let dir = logs_dir();
    // lebt bis zum Programmende (einmal je Start)
    let logger: &'static Logger = Box::leak(Box::new(Logger { dir: dir.clone(), lock: Mutex::new(()) }));
    if log::set_logger(logger).is_ok() {
        log::set_max_level(log::LevelFilter::Info);
    }
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let msg = info.payload().downcast_ref::<&str>().map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "(unbekannt)".into());
        let loc = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
        let bt = std::backtrace::Backtrace::force_capture().to_string();
        let thread = std::thread::current().name().unwrap_or("?").to_string();
        let text = diag::crash_text(&now(), env!("CARGO_PKG_VERSION"), &system(), &format!("{msg} (Thread {thread})"), &loc, &bt);
        let name = format!("{CRASH_PREFIX}{}.log", chrono::Local::now().format("%Y-%m-%d_%H-%M-%S"));
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join(&name), text);
        log::error!("Absturz: {msg} bei {loc} – Bericht {name}");
        prev(info);
    }));
    log::info!("SE Designer {} gestartet ({mode}) · {}", env!("CARGO_PKG_VERSION"), system());
}
