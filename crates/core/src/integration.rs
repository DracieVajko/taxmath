//! Registrácia aplikácie v systéme: vyhľadávanie (Štart / Spotlight /
//! spúšťač aplikácií) a voliteľné spustenie pri prihlásení.
//!
//! Všetky položky sú viditeľné a ručne odstrániteľné štandardné súbory:
//! `.lnk` v priečinkoch Start Menu a Startup (Windows), `.app` balík +
//! LaunchAgent (macOS), `.desktop` súbory (Linux). Žiadne položky v registri.
//! Nastavenia sú per-používateľ (mimo projektového súboru), stav sa číta zo
//! skutočných súborov na disku, takže prepínač v UI ukazuje pravdu aj vtedy,
//! keď položku používateľ vytvorí alebo zmaže mimo aplikácie.

use crate::i18n::pick;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

pub const APP_NAME: &str = "TaxMath";
pub const APP_ID: &str = "taxmath";
const BUNDLE_ID: &str = "com.taxmath.app";
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn default_true() -> bool {
    true
}

/// Voľby používateľa platné pre tento počítač, nie pre konkrétny projekt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prefs {
    /// Zobrazovať aplikáciu vo vyhľadávaní systému.
    #[serde(default = "default_true")]
    pub show_in_search: bool,
    /// Spúšťať aplikáciu pri prihlásení do systému.
    #[serde(default)]
    pub start_at_login: bool,
}

impl Default for Prefs {
    fn default() -> Self {
        Self { show_in_search: true, start_at_login: false }
    }
}

/// Skutočný stav registrácie zistený na disku.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Status {
    pub exe: PathBuf,
    pub os_label: &'static str,
    pub search_entry: Option<PathBuf>,
    pub search_registered: bool,
    /// Položka existuje a ukazuje na aktuálne exe (nie na starú kópiu po presune).
    pub search_current: bool,
    /// Položku smie aplikácia sama zmazať (nevlastné balíky sa nikdy nemažú).
    pub search_removable: bool,
    pub autostart_entry: Option<PathBuf>,
    pub autostart_registered: bool,
    pub autostart_current: bool,
    /// Windows: položka existuje, ale Správca úloh ju vypol.
    pub autostart_blocked: bool,
    /// macOS: exe už beží vnútri `.app` balíka, Spotlight ho indexuje sám.
    pub inside_app_bundle: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Dirs {
    home: PathBuf,
    config_root: PathBuf,
    data_root: PathBuf,
}

/// Cesty konfigurácie/dát podľa bežných konvencií operačného systému.
fn dirs_from_env() -> Dirs {
    let home = ["HOME", "USERPROFILE"]
        .iter()
        .find_map(std::env::var_os)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    if cfg!(target_os = "windows") {
        let appdata = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join("AppData").join("Roaming"));
        let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| appdata.clone());
        Dirs { home, config_root: appdata, data_root: local }
    } else if cfg!(target_os = "macos") {
        let support = home.join("Library").join("Application Support");
        Dirs { home, config_root: support.clone(), data_root: support }
    } else {
        let data_root = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local").join("share"));
        let config_root =
            std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".config"));
        Dirs { home, config_root, data_root }
    }
}

/// Priečinok pre dáta aplikácie, ktoré nie sú súčasťou projektu: kurzy ECB, logy, nastavenia okna.
pub fn data_dir() -> PathBuf {
    dirs_from_env().data_root.join(if cfg!(target_os = "linux") { "taxmath" } else { "TaxMath" })
}

/// Pomocný program nesmie vo Windows prebliknúť čiernym oknom konzoly.
pub(crate) fn hide_console(command: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = command;
}

struct Paths {
    search_entry: PathBuf,
    autostart_entry: PathBuf,
    /// macOS: nami vygenerovaný balík v `~/Applications`, inak `None`.
    generated_bundle: Option<PathBuf>,
    inside_app_bundle: bool,
}

fn app_bundle_ancestor(exe: &Path) -> Option<PathBuf> {
    exe.ancestors()
        .find(|path| {
            path.extension().is_some_and(|ext| ext == "app")
                && path.file_name().is_some_and(|name| name != ".app")
        })
        .map(|path| path.to_path_buf())
}

fn paths_for(dirs: &Dirs, exe: &Path) -> Option<Paths> {
    if cfg!(target_os = "windows") {
        let programs = dirs.config_root.join("Microsoft").join("Windows").join("Start Menu").join("Programs");
        Some(Paths {
            search_entry: programs.join("TaxMath.lnk"),
            autostart_entry: programs.join("Startup").join("TaxMath.lnk"),
            generated_bundle: None,
            inside_app_bundle: false,
        })
    } else if cfg!(target_os = "macos") {
        let generated = dirs.home.join("Applications").join("TaxMath.app");
        let (search_entry, generated_bundle, inside) = match app_bundle_ancestor(exe) {
            Some(bundle) => {
                let ours = bundle == generated && generated_marker(&bundle).exists();
                (bundle, ours.then_some(generated), true)
            }
            None => (generated.clone(), Some(generated), false),
        };
        Some(Paths {
            search_entry,
            autostart_entry: dirs.home.join("Library").join("LaunchAgents").join("com.taxmath.app.plist"),
            generated_bundle,
            inside_app_bundle: inside,
        })
    } else if cfg!(target_os = "linux") {
        Some(Paths {
            search_entry: dirs.data_root.join("applications").join("taxmath.desktop"),
            autostart_entry: dirs.config_root.join("autostart").join("taxmath.desktop"),
            generated_bundle: None,
            inside_app_bundle: false,
        })
    } else {
        None
    }
}

fn generated_marker(bundle: &Path) -> PathBuf {
    bundle.join("Contents").join("Resources").join(".taxmath-generated")
}

// ── Preferencie ─────────────────────────────────────────────────────────────

pub fn prefs_path() -> Option<PathBuf> {
    let dirs = dirs_from_env();
    let folder = if cfg!(target_os = "linux") { "taxmath" } else { "TaxMath" };
    Some(dirs.config_root.join(folder).join("integration.json"))
}

pub fn load_prefs() -> Prefs {
    load_prefs_at(&prefs_path().unwrap_or_else(|| PathBuf::from("integration.json")))
}

fn load_prefs_at(path: &Path) -> Prefs {
    std::fs::read(path).ok().and_then(|data| serde_json::from_slice(&data).ok()).unwrap_or_default()
}

pub fn save_prefs(prefs: &Prefs) -> Result<PathBuf, String> {
    let path = prefs_path()
        .ok_or(pick("nepodarilo sa určiť priečinok nastavení", "the settings folder was not found"))?;
    save_prefs_at(prefs, &path)?;
    Ok(path)
}

fn save_prefs_at(prefs: &Prefs, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let data = serde_json::to_vec_pretty(prefs).map_err(|e| e.to_string())?;
    std::fs::write(path, data).map_err(|e| format!("{}: {e}", path.display()))
}

// ── Stav ────────────────────────────────────────────────────────────────────

pub fn status() -> Status {
    let exe = current_exe();
    let mut status = status_for(&dirs_from_env(), &exe);
    status.autostart_blocked = status.autostart_registered && disabled_in_task_manager();
    status
}

pub fn current_exe() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|_| PathBuf::from("taxmath"))
}

fn status_for(dirs: &Dirs, exe: &Path) -> Status {
    let os_label = if cfg!(target_os = "windows") {
        "Windows"
    } else if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "linux") {
        "Linux"
    } else {
        "?"
    };
    let Some(paths) = paths_for(dirs, exe) else {
        return Status {
            exe: exe.to_path_buf(),
            os_label,
            search_entry: None,
            search_registered: false,
            search_current: false,
            search_removable: false,
            autostart_entry: None,
            autostart_registered: false,
            autostart_current: false,
            autostart_blocked: false,
            inside_app_bundle: false,
        };
    };
    let search_registered = paths.search_entry.exists();
    let search_current = search_registered && entry_points_to(&paths.search_entry, exe, &paths);
    let autostart_registered = paths.autostart_entry.exists();
    let autostart_current = autostart_registered && entry_points_to(&paths.autostart_entry, exe, &paths);
    let search_removable = if cfg!(target_os = "macos") { paths.generated_bundle.is_some() } else { true };
    Status {
        exe: exe.to_path_buf(),
        os_label,
        search_entry: Some(paths.search_entry),
        search_registered,
        search_current,
        search_removable,
        autostart_entry: Some(paths.autostart_entry),
        autostart_registered,
        autostart_current,
        autostart_blocked: false,
        inside_app_bundle: paths.inside_app_bundle,
    }
}

/// Skúma, či existujúca položka ukazuje na aktuálne exe. Pri presune exe
/// tak vieme položku ticho obnoviť na novú cestu.
fn entry_points_to(entry: &Path, exe: &Path, paths: &Paths) -> bool {
    if cfg!(target_os = "windows") {
        // Do popisu zástupcu ukladáme celú cestu k exe; hľadáme ju ako
        // UTF‑16LE priamo v binárnom obsahu `.lnk`.
        let Ok(bytes) = std::fs::read(entry) else { return false };
        let needle: Vec<u8> = exe.to_string_lossy().encode_utf16().flat_map(u16::to_le_bytes).collect();
        return !needle.is_empty() && bytes.windows(needle.len()).any(|w| w == needle.as_slice());
    }
    if cfg!(target_os = "macos") {
        if paths.inside_app_bundle {
            return true; // sám balík je položka vo vyhľadávaní
        }
        let wrapper = entry.join("Contents").join("MacOS").join("TaxMath");
        return std::fs::read_to_string(wrapper).is_ok_and(|text| text.contains(&*exe.to_string_lossy()));
    }
    if cfg!(target_os = "linux") {
        let Ok(text) = std::fs::read_to_string(entry) else { return false };
        let exe_text = exe.to_string_lossy();
        return text.lines().any(|line| line.starts_with("Exec=") && line.contains(exe_text.as_ref()));
    }
    false
}

// ── Vyhľadávanie v systéme ──────────────────────────────────────────────────

pub fn ensure_search_entry() -> Result<PathBuf, String> {
    ensure_search_entry_for(&dirs_from_env(), &current_exe())
}

fn ensure_search_entry_for(dirs: &Dirs, exe: &Path) -> Result<PathBuf, String> {
    let paths = paths_for(dirs, exe)
        .ok_or(pick("tento operačný systém sa nepodporuje", "this operating system is not supported"))?;
    if cfg!(target_os = "windows") {
        let icon = install_windows_icon(dirs, exe);
        create_shortcut(exe, &paths.search_entry, &icon)?;
    } else if cfg!(target_os = "linux") {
        ensure_linux_icon(dirs, exe);
        write_file(&paths.search_entry, &desktop_entry(exe, "taxmath", false))?;
        refresh_desktop_database(&paths.search_entry);
    } else if cfg!(target_os = "macos") {
        if paths.inside_app_bundle {
            return Ok(paths.search_entry); // balík indexuje Spotlight sám
        }
        let bundle = paths.generated_bundle.clone().expect("macOS generated bundle");
        write_app_bundle(&bundle, exe)?;
        register_app_bundle(&bundle);
        return Ok(bundle);
    }
    Ok(paths.search_entry)
}

pub fn remove_search_entry() -> Result<usize, String> {
    remove_search_entry_for(&dirs_from_env(), &current_exe())
}

fn remove_search_entry_for(dirs: &Dirs, exe: &Path) -> Result<usize, String> {
    let paths = paths_for(dirs, exe)
        .ok_or(pick("tento operačný systém sa nepodporuje", "this operating system is not supported"))?;
    let mut removed = 0;
    if cfg!(target_os = "macos") {
        match &paths.generated_bundle {
            Some(bundle) if generated_marker(bundle).exists() => {
                std::fs::remove_dir_all(bundle).map_err(|e| format!("{}: {e}", bundle.display()))?;
                unregister_app_bundle(bundle);
                removed += 1;
            }
            _ => {
                return Err(pick(
                    "aplikácia beží z vlastného .app balíka; ten sa z vyhľadávania neodstraňuje",
                    "the app runs from its own .app bundle, which stays in the search",
                )
                .into());
            }
        }
    } else if paths.search_entry.exists() {
        std::fs::remove_file(&paths.search_entry)
            .map_err(|e| format!("{}: {e}", paths.search_entry.display()))?;
        removed += 1;
        refresh_desktop_database(&paths.search_entry);
    }
    Ok(removed)
}

// ── Spustenie pri prihlásení ────────────────────────────────────────────────

pub fn set_autostart(enabled: bool) -> Result<PathBuf, String> {
    if enabled {
        clear_task_manager_flag();
    }
    set_autostart_for(&dirs_from_env(), &current_exe(), enabled)
}

fn set_autostart_for(dirs: &Dirs, exe: &Path, enabled: bool) -> Result<PathBuf, String> {
    let paths = paths_for(dirs, exe)
        .ok_or(pick("tento operačný systém sa nepodporuje", "this operating system is not supported"))?;
    if cfg!(target_os = "windows") {
        if enabled {
            let icon = install_windows_icon(dirs, exe);
            create_shortcut(exe, &paths.autostart_entry, &icon)?;
        } else {
            remove_file_if_exists(&paths.autostart_entry)?;
        }
    } else if cfg!(target_os = "linux") {
        if enabled {
            write_file(&paths.autostart_entry, &desktop_entry(exe, "taxmath", true))?;
        } else {
            remove_file_if_exists(&paths.autostart_entry)?;
        }
        refresh_desktop_database(&paths.autostart_entry);
    } else if cfg!(target_os = "macos") {
        let program = match &paths.generated_bundle {
            Some(bundle) if !paths.inside_app_bundle => bundle.join("Contents").join("MacOS").join("TaxMath"),
            _ => exe.to_path_buf(),
        };
        if enabled {
            write_file(&paths.autostart_entry, &launch_agent_plist(&program))?;
            launchctl(&paths.autostart_entry, true);
        } else {
            launchctl(&paths.autostart_entry, false);
            remove_file_if_exists(&paths.autostart_entry)?;
        }
    }
    Ok(paths.autostart_entry)
}

fn remove_file_if_exists(path: &Path) -> Result<(), String> {
    if path.exists() {
        std::fs::remove_file(path).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

fn write_file(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(path, content).map_err(|e| format!("{}: {e}", path.display()))
}

// ── Príkazy bez okna ────────────────────────────────────────────────────────

pub enum Command {
    Status,
    Install { start_at_login: bool },
    Remove,
}

/// Spoločné pre okno aj príkazový riadok. Vracia text na vypísanie.
pub fn run_command(command: Command) -> Result<String, String> {
    let mut prefs = load_prefs();
    match command {
        Command::Status => {}
        Command::Install { start_at_login } => {
            ensure_search_entry()?;
            prefs.show_in_search = true;
            if start_at_login {
                set_autostart(true)?;
                prefs.start_at_login = true;
            }
            save_prefs(&prefs)?;
        }
        Command::Remove => {
            remove_search_entry()?;
            set_autostart(false)?;
            prefs = Prefs { show_in_search: false, start_at_login: false };
            save_prefs(&prefs)?;
        }
    }
    let status = status();
    let row = |label: &str, on: bool, path: &Option<PathBuf>| {
        let path = path.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "-".into());
        format!("{label}: {} ({path})", if on { pick("áno", "yes") } else { pick("nie", "no") })
    };
    Ok([
        format!("TaxMath: {}", status.exe.display()),
        row(pick("Vyhľadávanie systému", "System search"), status.search_registered, &status.search_entry),
        row(
            pick("Spustenie pri prihlásení", "Start at sign-in"),
            status.autostart_registered && !status.autostart_blocked,
            &status.autostart_entry,
        ),
    ]
    .join("\n"))
}

// ── Zladenie pri štarte ─────────────────────────────────────────────────────

/// Jednorazové zladenie položiek s uloženými voľbami. Vracia správy pre log.
/// Vyhľadávanie obnoví, keď položka chýba alebo ukazuje na staré exe.
/// Autostart obnoví iba vtedy, keď položka existuje (jej ručné zmazanie
/// mimo aplikácie sa rešpektuje a voľba sa prepíše na `false`).
pub fn reconcile_on_startup() -> Result<Vec<String>, String> {
    if std::env::var_os("TAXMATH_NO_SYSTEM_INTEGRATION").is_some() {
        return Ok(vec!["systémová integrácia preskočená (TAXMATH_NO_SYSTEM_INTEGRATION)".into()]);
    }
    let dirs = dirs_from_env();
    let exe = current_exe();
    let mut prefs = load_prefs();
    let before = prefs.clone();
    let mut notes = Vec::new();
    let status = status_for(&dirs, &exe);
    if prefs.show_in_search && !status.search_current {
        match ensure_search_entry_for(&dirs, &exe) {
            Ok(path) => notes.push(format!("vyhľadávanie: obnovená položka {}", path.display())),
            Err(error) => notes.push(format!("vyhľadávanie: obnovu sa nepodarilo zapísať ({error})")),
        }
    }
    if status.autostart_registered {
        if !status.autostart_current {
            match set_autostart_for(&dirs, &exe, true) {
                Ok(path) => notes.push(format!("autostart: aktualizovaná položka {}", path.display())),
                Err(error) => notes.push(format!("autostart: aktualizácia zlyhala ({error})")),
            }
        }
    } else if prefs.start_at_login {
        prefs.start_at_login = false;
        notes.push("autostart: položka bola odstránená mimo aplikácie, voľba vypnutá".into());
    }
    if prefs != before {
        save_prefs(&prefs)?;
    }
    Ok(notes)
}

// ── Windows: zástupca cez WScript.Shell ─────────────────────────────────────

#[cfg(target_os = "windows")]
fn create_shortcut(exe: &Path, lnk: &Path, icon: &Path) -> Result<(), String> {
    if let Some(parent) = lnk.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let working_dir = exe.parent().unwrap_or_else(|| Path::new("."));
    let description = format!("TaxMath — {}", exe.display());
    let icon_value = format!("{},0", icon.display());
    // Cesty posielame cez prostredie, nie cez text skriptu: žiadne problémy
    // s úvodzovkami, apostrofmi ani `$` v cestách.
    let script = "$ErrorActionPreference='Stop'; \
        $ws=New-Object -ComObject WScript.Shell; \
        $s=$ws.CreateShortcut($env:TAXMATH_LNK_PATH); \
        $s.TargetPath=$env:TAXMATH_LNK_EXE; \
        $s.WorkingDirectory=$env:TAXMATH_LNK_DIR; \
        $s.Description=$env:TAXMATH_LNK_DESC; \
        $s.IconLocation=$env:TAXMATH_LNK_ICON; \
        $s.Save()";
    let mut command = std::process::Command::new(system_program("WindowsPowerShell\\v1.0\\powershell.exe"));
    hide_console(&mut command);
    command
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("TAXMATH_LNK_PATH", lnk)
        .env("TAXMATH_LNK_EXE", exe)
        .env("TAXMATH_LNK_DIR", working_dir)
        .env("TAXMATH_LNK_DESC", &description)
        .env("TAXMATH_LNK_ICON", &icon_value);
    let output = output_within(command, std::time::Duration::from_secs(30))
        .map_err(|e| format!("powershell.exe: {e}"))?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(format!(
            "{} {}: {detail}",
            pick("nepodarilo sa vytvoriť", "could not create"),
            lnk.display()
        ));
    }
    Ok(())
}

/// Ako `Command::output`, ale nečaká donekonečna: keď Windows spustenie PowerShellu zablokuje,
/// aplikácia by inak zamrzla. Po limite sa na koniec procesu nečaká, zablokovaný sa nemusí dať ukončiť.
#[cfg(any(target_os = "windows", test))]
fn output_within(
    mut command: std::process::Command,
    limit: std::time::Duration,
) -> std::io::Result<std::process::Output> {
    use std::process::Stdio;
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn()?;
    let started = std::time::Instant::now();
    while child.try_wait()?.is_none() {
        if started.elapsed() >= limit {
            let _ = child.kill();
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                pick(
                    "Windows neodpovedá, skús reštartovať počítač",
                    "Windows does not respond, try restarting the computer",
                ),
            ));
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    child.wait_with_output()
}

/// Celá cesta do System32, aby sa nespustil program rovnakého mena z iného priečinka.
#[cfg(target_os = "windows")]
fn system_program(relative: &str) -> PathBuf {
    let root = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from("C:\\Windows"), PathBuf::from);
    root.join("System32").join(relative)
}

#[cfg(target_os = "windows")]
const STARTUP_APPROVED: &str =
    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder";

/// Správca úloh vie spustenie vypnúť bez zmazania zástupcu; prepínač v aplikácii to má ukázať.
#[cfg(target_os = "windows")]
fn disabled_in_task_manager() -> bool {
    let mut command = std::process::Command::new(system_program("reg.exe"));
    hide_console(&mut command);
    let output = command.args(["query", STARTUP_APPROVED, "/v", "TaxMath.lnk"]).output();
    output.is_ok_and(|out| out.status.success() && startup_flag_is_off(&String::from_utf8_lossy(&out.stdout)))
}

#[cfg(not(target_os = "windows"))]
fn disabled_in_task_manager() -> bool {
    false
}

/// Prvý bajt hodnoty je párny pri zapnutej a nepárny pri vypnutej položke.
#[cfg(any(target_os = "windows", test))]
fn startup_flag_is_off(output: &str) -> bool {
    output
        .split_once("REG_BINARY")
        .and_then(|(_, value)| u8::from_str_radix(value.trim().get(..2)?, 16).ok())
        .is_some_and(|byte| byte % 2 == 1)
}

/// Zapnutie v aplikácii zruší vypnutie zo Správcu úloh (iba pre vlastnú položku).
#[cfg(target_os = "windows")]
fn clear_task_manager_flag() {
    if disabled_in_task_manager() {
        let mut command = std::process::Command::new(system_program("reg.exe"));
        hide_console(&mut command);
        let _ = command.args(["delete", STARTUP_APPROVED, "/v", "TaxMath.lnk", "/f"]).output();
    }
}

#[cfg(not(target_os = "windows"))]
fn clear_task_manager_flag() {}

#[cfg(not(target_os = "windows"))]
fn create_shortcut(_exe: &Path, _lnk: &Path, _icon: &Path) -> Result<(), String> {
    Err("zástupcovia .lnk sú iba pre Windows".into())
}

fn install_windows_icon(dirs: &Dirs, exe: &Path) -> PathBuf {
    // Stabilná kópia ikony v LOCALAPPDATA, aby zástupca fungoval aj po
    // presune samotného exe. Bez nájdenej ikony použijeme ikonu exe.
    if let Some(source) = find_asset(exe, "taxmath.ico") {
        let target = dirs.data_root.join("TaxMath").join("taxmath.ico");
        if std::fs::create_dir_all(target.parent().unwrap()).is_ok()
            && std::fs::copy(&source, &target).is_ok()
        {
            return target;
        }
    }
    exe.to_path_buf()
}

// ── Linux: .desktop ─────────────────────────────────────────────────────────

/// Obsah `.desktop` súboru. `autostart=true` je verzia bez argumentu súboru
/// pre priečinok `autostart`.
fn desktop_entry(exe: &Path, icon: &str, autostart: bool) -> String {
    let quoted = desktop_quote(&exe.to_string_lossy());
    let exec = if autostart { quoted } else { format!("{quoted} %F") };
    let mut text = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Version=1.0\n\
         Name={APP_NAME}\n\
         GenericName=Investment tax calculator\n\
         Comment=Daňové podklady z investícií pre rezidenta SR\n\
         Exec={exec}\n\
         Icon={icon}\n\
         Terminal=false\n\
         StartupNotify=true\n\
         StartupWMClass={APP_ID}\n\
         Categories=Office;Finance;Economy;\n\
         Keywords=tax;investment;finance;daň;investície;\n"
    );
    if autostart {
        text.push_str("X-GNOME-Autostart-enabled=true\n");
    }
    text
}

/// Citovanie podľa špecifikácie Desktop Entry: vnútri …" znaky \, ", $ a `.
fn desktop_quote(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        if matches!(ch, '"' | '\\' | '$' | '`') {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('"');
    out
}

fn ensure_linux_icon(dirs: &Dirs, exe: &Path) {
    let scalable = dirs.data_root.join("icons").join("hicolor").join("scalable").join("apps");
    if let Some(svg) = find_asset(exe, "taxmath.svg") {
        let target = scalable.join("taxmath.svg");
        if std::fs::create_dir_all(&scalable).is_ok() {
            let _ = std::fs::copy(&svg, &target);
        }
    }
    let big = dirs.data_root.join("icons").join("hicolor").join("256x256").join("apps");
    if let Some(png) = find_asset(exe, "taxmath.png") {
        let target = big.join("taxmath.png");
        if std::fs::create_dir_all(&big).is_ok() {
            let _ = std::fs::copy(&png, &target);
        }
    }
}

fn refresh_desktop_database(entry: &Path) {
    // Ak je k dispozícii, obnoví index spúšťača; chyba nie je kritická,
    // väčšina prostredí si priečinok všimne sama.
    if let Some(dir) = entry.parent() {
        let _ = std::process::Command::new("update-desktop-database")
            .arg(dir)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

// ── macOS: balík .app a LaunchAgent ─────────────────────────────────────────

fn xml_escape(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn info_plist() -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n\
         <key>CFBundleName</key><string>{APP_NAME}</string>\n\
         <key>CFBundleDisplayName</key><string>{APP_NAME}</string>\n\
         <key>CFBundleIdentifier</key><string>{BUNDLE_ID}</string>\n\
         <key>CFBundleExecutable</key><string>TaxMath</string>\n\
         <key>CFBundlePackageType</key><string>APPL</string>\n\
         <key>CFBundleShortVersionString</key><string>{VERSION}</string>\n\
         <key>LSMinimumSystemVersion</key><string>10.13</string>\n\
         <key>NSHighResolutionCapable</key><true/>\n\
         </dict>\n</plist>\n"
    )
}

fn launch_agent_plist(program: &Path) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n<dict>\n\
         <key>Label</key><string>{BUNDLE_ID}</string>\n\
         <key>ProgramArguments</key>\n<array>\n\
         <string>{}</string>\n</array>\n\
         <key>RunAtLoad</key><true/>\n\
         </dict>\n</plist>\n",
        xml_escape(&program.to_string_lossy())
    )
}

fn shell_single_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// Vytvorí (alebo obnoví) balík, ktorého spustiteľný súbor len predáva
/// argumenty skutočnému exe. Balík slúži na indexovanie v Spotlighte.
fn write_app_bundle(bundle: &Path, exe: &Path) -> Result<(), String> {
    let macos_dir = bundle.join("Contents").join("MacOS");
    let resources = bundle.join("Contents").join("Resources");
    std::fs::create_dir_all(&macos_dir).map_err(|e| format!("{}: {e}", macos_dir.display()))?;
    std::fs::create_dir_all(&resources).map_err(|e| format!("{}: {e}", resources.display()))?;
    write_file(&bundle.join("Contents").join("Info.plist"), &info_plist())?;
    let wrapper = format!("#!/bin/sh\nexec {} \"$@\"\n", shell_single_quote(&exe.to_string_lossy()));
    let wrapper_path = macos_dir.join("TaxMath");
    write_file(&wrapper_path, &wrapper)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&wrapper_path, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| format!("{}: {e}", wrapper_path.display()))?;
    }
    write_file(&generated_marker(bundle), &format!("{}\n", exe.display()))
}

fn register_app_bundle(bundle: &Path) {
    let lsregister = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister";
    let program = if Path::new(lsregister).exists() { lsregister } else { "lsregister" };
    let _ = std::process::Command::new(program)
        .args(["-f"])
        .arg(bundle)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

fn unregister_app_bundle(bundle: &Path) {
    let lsregister = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister";
    let program = if Path::new(lsregister).exists() { lsregister } else { "lsregister" };
    let _ = std::process::Command::new(program)
        .args(["-u"])
        .arg(bundle)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

fn launchctl(plist: &Path, load: bool) {
    let uid = std::env::var("UID")
        .ok()
        .filter(|v| !v.is_empty())
        .or_else(|| {
            std::process::Command::new("id").arg("-u").output().ok().and_then(|o| {
                let text = String::from_utf8_lossy(&o.stdout).trim().to_string();
                (!text.is_empty()).then_some(text)
            })
        })
        .unwrap_or_else(|| "501".into());
    let domain = format!("gui/{uid}");
    let _ = if load {
        match std::process::Command::new("launchctl").args(["bootstrap", &domain]).arg(plist).status() {
            Ok(status) if status.success() => Ok(status),
            _ => std::process::Command::new("launchctl").args(["load", "-w"]).arg(plist).status(),
        }
    } else {
        match std::process::Command::new("launchctl").args(["bootout", &domain]).arg(plist).status() {
            Ok(status) if status.success() => Ok(status),
            _ => std::process::Command::new("launchctl").args(["unload", "-w"]).arg(plist).status(),
        }
    };
}

// ── Pomocné: hľadanie dodanej ikony ─────────────────────────────────────────

/// Ikona môže ležať vedľa exe, v `packaging/` vedľa exe, v koreňovom
/// priečinku projektu (dev build: exe je v `target/release`) alebo v cwd.
fn find_asset(exe: &Path, file_name: &str) -> Option<PathBuf> {
    let mut candidates: VecDeque<PathBuf> = VecDeque::new();
    let mut push = |path: PathBuf| {
        if !candidates.contains(&path) {
            candidates.push_back(path);
        }
    };
    if let Some(dir) = exe.parent() {
        push(dir.join(file_name));
        push(dir.join("packaging").join(file_name));
        for ancestor in dir.ancestors().take(5) {
            push(ancestor.join("packaging").join(file_name));
            push(ancestor.join(file_name));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        push(cwd.join(file_name));
        push(cwd.join("packaging").join(file_name));
    }
    candidates.into_iter().find(|path| path.is_file())
}

pub fn icon_asset(file_name: &str) -> Option<PathBuf> {
    find_asset(&current_exe(), file_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("taxmath-integration-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[cfg(windows)]
    fn test_dirs(root: &Path) -> Dirs {
        Dirs { home: root.join("home"), config_root: root.join("config"), data_root: root.join("data") }
    }

    #[test]
    fn desktop_entry_quotes_and_autostart_has_no_file_argument() {
        let exe = Path::new("/tmp/moje $aplikacie/tax\"math");
        let main = desktop_entry(exe, "taxmath", false);
        assert!(main.contains("Exec=\"/tmp/moje \\$aplikacie/tax\\\"math\" %F"), "{main}");
        assert!(main.contains("Name=TaxMath"));
        let auto = desktop_entry(exe, "taxmath", true);
        assert!(!auto.contains("%F"));
        assert!(auto.contains("X-GNOME-Autostart-enabled=true"));
    }

    #[test]
    fn plist_and_wrapper_escape_special_characters() {
        let plist = launch_agent_plist(Path::new("/Users/a&b/<x>/TaxMath"));
        assert!(plist.contains("/Users/a&amp;b/&lt;x&gt;/TaxMath"));
        assert!(plist.contains("com.taxmath.app"));
        assert_eq!(shell_single_quote("a'b"), "'a'\\''b'");
    }

    #[test]
    fn task_manager_switch_is_recognised() {
        let row = |value: &str| format!("\r\nHKEY\r\n    TaxMath.lnk    REG_BINARY    {value}\r\n");
        assert!(startup_flag_is_off(&row("030000001122334455667788")));
        assert!(!startup_flag_is_off(&row("020000000000000000000000")));
        assert!(!startup_flag_is_off(""));
    }

    #[test]
    fn prefs_default_to_search_on_and_autostart_off() {
        let prefs = Prefs::default();
        assert!(prefs.show_in_search);
        assert!(!prefs.start_at_login);
        let root = temp_dir("prefs");
        let path = root.join("integration.json");
        save_prefs_at(&Prefs { show_in_search: false, start_at_login: true }, &path).unwrap();
        assert_eq!(load_prefs_at(&path), Prefs { show_in_search: false, start_at_login: true });
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn app_bundle_is_generated_and_marked() {
        let root = temp_dir("bundle");
        let bundle = root.join("TaxMath.app");
        let exe = root.join("skutočné").join("taxmath");
        write_app_bundle(&bundle, &exe).unwrap();
        assert!(generated_marker(&bundle).exists());
        let wrapper = std::fs::read_to_string(bundle.join("Contents").join("MacOS").join("TaxMath")).unwrap();
        assert!(wrapper.contains("skutočné"));
        assert!(
            std::fs::read_to_string(bundle.join("Contents").join("Info.plist"))
                .unwrap()
                .contains("com.taxmath.app")
        );
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_stuck_program_does_not_block_the_app() {
        let mut slow = std::process::Command::new(if cfg!(windows) { "ping" } else { "sleep" });
        slow.args(if cfg!(windows) { &["-n", "20", "127.0.0.1"][..] } else { &["20"][..] });
        let started = std::time::Instant::now();
        let error = output_within(slow, std::time::Duration::from_millis(300)).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
        assert!(started.elapsed().as_secs() < 10);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn windows_shortcut_lifecycle_in_temp_appdata() {
        let root = temp_dir("win");
        let dirs = test_dirs(&root);
        let exe = root.join("Program Files").join("TaxMath").join("taxmath.exe");
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::write(&exe, b"fake").unwrap();

        let entry = ensure_search_entry_for(&dirs, &exe).unwrap();
        assert!(entry.exists(), "zástuca sa nevytvoril: {}", entry.display());
        let paths = paths_for(&dirs, &exe).unwrap();
        assert!(entry_points_to(&entry, &exe, &paths));

        let auto = set_autostart_for(&dirs, &exe, true).unwrap();
        assert!(auto.exists());
        assert!(entry_points_to(&auto, &exe, &paths));

        let status = status_for(&dirs, &exe);
        assert!(status.search_registered && status.search_current);
        assert!(status.autostart_registered && status.autostart_current);

        set_autostart_for(&dirs, &exe, false).unwrap();
        assert!(!auto.exists());
        assert_eq!(remove_search_entry_for(&dirs, &exe).unwrap(), 1);
        assert!(!entry.exists());
        std::fs::remove_dir_all(root).unwrap();
    }
}
