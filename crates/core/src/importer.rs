//! Most k Python skriptom. Jadro ich spúšťa ako samostatný proces bez shellu.

use crate::model::{SCHEMA_VERSION, Statement};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

#[derive(Debug, thiserror::Error)]
pub enum BridgeError {
    #[error("Python sa nedá spustiť ({program}): {source}")]
    Spawn { program: String, source: std::io::Error },
    #[error("{0}")]
    Script(String),
    #[error("skript vrátil neplatné dáta: {0}")]
    Json(#[from] serde_json::Error),
    #[error("skript používa inú verziu formátu ({0})")]
    Schema(u32),
    #[error("priečinok python/ sa nenašiel, nastav TAXMATH_PYTHON_DIR")]
    MissingScripts,
}

fn script_dir() -> Result<PathBuf, BridgeError> {
    let candidates = [
        std::env::var_os("TAXMATH_PYTHON_DIR").map(PathBuf::from),
        std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.join("python"))),
        Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../python")),
    ];
    candidates
        .into_iter()
        .flatten()
        .find(|dir| dir.join("run_import.py").is_file())
        .ok_or(BridgeError::MissingScripts)
}

fn interpreter(dir: &Path) -> PathBuf {
    if let Some(custom) = std::env::var_os("TAXMATH_PYTHON") {
        return custom.into();
    }
    let venv = dir.join(if cfg!(windows) { ".venv/Scripts/python.exe" } else { ".venv/bin/python" });
    if venv.is_file() {
        return venv;
    }
    if cfg!(windows) { "python" } else { "python3" }.into()
}

fn run(script: &str, args: &[&Path], stdin: &[u8]) -> Result<Output, BridgeError> {
    let dir = script_dir()?;
    let program = interpreter(&dir);
    let mut command = Command::new(&program);
    // -I: neimportovať moduly z aktuálneho priečinka, kde môžu ležať stiahnuté súbory.
    command
        .arg("-X")
        .arg("utf8")
        .arg("-I")
        .arg(dir.join(script))
        .args(args)
        .env("PYTHONIOENCODING", "utf-8")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let spawn_error = |source| BridgeError::Spawn { program: program.display().to_string(), source };
    let mut child = command.spawn().map_err(spawn_error)?;
    if let Some(mut pipe) = child.stdin.take() {
        // Ak skript skončí skôr, dôvod je v stderr; chyba zápisu by ho zakryla.
        let _ = pipe.write_all(stdin);
    }
    let output = child.wait_with_output().map_err(spawn_error)?;
    if output.status.success() {
        return Ok(output);
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let reason = stderr.trim().lines().last().unwrap_or("skript zlyhal bez popisu");
    Err(BridgeError::Script(reason.to_owned()))
}

/// Načíta jeden výpis. Formát brokera skript rozpozná podľa obsahu.
pub fn import_statement(file: &Path) -> Result<Statement, BridgeError> {
    let output = run("run_import.py", &[file], b"")?;
    let statement: Statement = serde_json::from_slice(&output.stdout)?;
    if statement.schema != SCHEMA_VERSION {
        return Err(BridgeError::Schema(statement.schema));
    }
    Ok(statement)
}

/// Uloží podklady do .xlsx.
pub fn export_xlsx(report_json: &[u8], target: &Path) -> Result<(), BridgeError> {
    run("run_export.py", &[target], report_json).map(drop)
}

/// Stiahne historické kurzy z webu ECB.
pub fn download_rates(target: &Path) -> Result<(), BridgeError> {
    run("run_rates.py", &[target], b"").map(drop)
}

/// Aktualizuje zdrojové súbory aplikácie z GitHub repozitára.
pub fn update(root: &Path) -> Result<String, BridgeError> {
    let output = run("run_update.py", &[root], b"")?;
    let message = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if message.is_empty() { Ok("Aktualizácia dokončená.".to_owned()) } else { Ok(message) }
}

/// Pošle otázku asistentovi na nakonfigurovaný OpenAI-kompatibilný endpoint.
/// Sieť volá iba používateľ, keď stlačí Poslať.
pub fn chat(request_json: &[u8]) -> Result<String, BridgeError> {
    let output = run("run_agent.py", &[], request_json)?;
    let value: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    let answer = value.get("answer").and_then(|item| item.as_str()).unwrap_or_default();
    if answer.trim().is_empty() {
        return Err(BridgeError::Script("asistent vrátil prázdnu odpoveď".into()));
    }
    Ok(answer.to_owned())
}
