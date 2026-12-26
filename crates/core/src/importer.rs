//! Most k Python skriptom. Jadro ich spúšťa ako samostatný proces bez shellu.

use crate::i18n::pick;
use crate::model::{SCHEMA_VERSION, Statement};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// Podvrhnutý alebo poškodený súbor nesmie nechať import visieť navždy.
const TIMEOUT: Duration = Duration::from_secs(300);

#[derive(Debug, thiserror::Error)]
pub enum BridgeError {
    #[error("{} ({program}): {source}", pick("Python sa nedá spustiť", "Python cannot be started"))]
    Spawn { program: String, source: std::io::Error },
    #[error("{0}")]
    Script(String),
    #[error("{}: {}", pick("skript vrátil neplatné dáta", "the script returned invalid data"), .0)]
    Json(#[from] serde_json::Error),
    #[error("{} ({})", pick("skript používa inú verziu formátu", "the script uses another format version"), .0)]
    Schema(u32),
    #[error(
        "{}",
        pick(
            "chýba priečinok python, stiahni aplikáciu znova",
            "the python folder is missing, download the app again"
        )
    )]
    MissingScripts,
    #[error(
        "{}",
        pick("spracovanie trvalo príliš dlho a bolo zastavené", "processing took too long and was stopped")
    )]
    Timeout,
}

/// Vedľa programu, v `Resources` balíka macOS alebo v koreni repozitára pri vlastnom zostavení.
fn script_dir() -> Result<PathBuf, BridgeError> {
    let exe = crate::integration::current_exe();
    let near =
        exe.ancestors().skip(1).take(4).flat_map(|dir| [dir.join("python"), dir.join("Resources/python")]);
    std::env::var_os("TAXMATH_PYTHON_DIR")
        .map(PathBuf::from)
        .into_iter()
        .chain(near)
        .find(|dir| dir.join("run_import.py").is_file())
        .ok_or(BridgeError::MissingScripts)
}

/// Pribalený Python z vydania, potom vývojové prostredie, nakoniec Python zo systému.
fn interpreter(dir: &Path) -> PathBuf {
    if let Some(custom) = std::env::var_os("TAXMATH_PYTHON") {
        return custom.into();
    }
    let local = if cfg!(windows) {
        ["runtime/python.exe", ".venv/Scripts/python.exe"]
    } else {
        ["runtime/bin/python3", ".venv/bin/python"]
    };
    local
        .iter()
        .map(|path| dir.join(path))
        .find(|path| path.is_file())
        .unwrap_or_else(|| if cfg!(windows) { "python" } else { "python3" }.into())
}

fn read_all(pipe: Option<impl Read + Send + 'static>) -> JoinHandle<Vec<u8>> {
    std::thread::spawn(move || {
        let mut data = Vec::new();
        if let Some(mut pipe) = pipe {
            let _ = pipe.read_to_end(&mut data);
        }
        data
    })
}

/// Vráti štandardný výstup skriptu, ak skončil úspešne.
fn run(script: &str, args: &[&Path], stdin: &[u8]) -> Result<Vec<u8>, BridgeError> {
    let dir = script_dir()?;
    let program = interpreter(&dir);
    let mut command = Command::new(&program);
    // -I: neimportovať moduly z aktuálneho priečinka, kde môžu ležať stiahnuté súbory.
    // -B: nezapisovať .pyc do priečinka aplikácie (v macOS by porušili podpis balíka).
    command
        .args(["-X", "utf8", "-I", "-B"])
        .arg(dir.join(script))
        .args(args)
        .env("TAXMATH_LANG", crate::i18n::code())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    crate::integration::hide_console(&mut command);
    let spawn_error = |source| BridgeError::Spawn { program: program.display().to_string(), source };
    let mut child = command.spawn().map_err(spawn_error)?;
    let (output, errors) = (read_all(child.stdout.take()), read_all(child.stderr.take()));
    if let Some(mut pipe) = child.stdin.take() {
        // Ak skript skončí skôr, dôvod je v stderr; chyba zápisu by ho zakryla.
        let _ = pipe.write_all(stdin);
    }
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(spawn_error)? {
            break status;
        }
        if started.elapsed() > TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            return Err(BridgeError::Timeout);
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    if status.success() {
        return Ok(output.join().unwrap_or_default());
    }
    let stderr = errors.join().unwrap_or_default();
    let stderr = String::from_utf8_lossy(&stderr);
    let unknown = pick("skript zlyhal bez popisu", "the script failed without a description");
    Err(BridgeError::Script(stderr.trim().lines().last().unwrap_or(unknown).to_owned()))
}

/// Načíta jeden výpis. Formát brokera skript rozpozná podľa obsahu.
pub fn import_statement(file: &Path) -> Result<Statement, BridgeError> {
    let output = run("run_import.py", &[file], b"")?;
    let statement: Statement = serde_json::from_slice(&output)?;
    if statement.schema != SCHEMA_VERSION {
        return Err(BridgeError::Schema(statement.schema));
    }
    Ok(statement)
}

/// Uloží podklady do .xlsx.
pub fn export_xlsx(report_json: &[u8], target: &Path) -> Result<(), BridgeError> {
    run("run_export.py", &[target], report_json).map(drop)
}

/// Pošle otázku asistentovi na nakonfigurovaný OpenAI-kompatibilný endpoint.
/// Sieť volá iba používateľ, keď stlačí Poslať.
pub fn chat(request_json: &[u8]) -> Result<String, BridgeError> {
    let output = run("run_agent.py", &[], request_json)?;
    let value: serde_json::Value = serde_json::from_slice(&output)?;
    let answer = value.get("answer").and_then(|item| item.as_str()).unwrap_or_default();
    if answer.trim().is_empty() {
        return Err(BridgeError::Script(
            pick("asistent vrátil prázdnu odpoveď", "the assistant returned an empty answer").into(),
        ));
    }
    Ok(answer.to_owned())
}
