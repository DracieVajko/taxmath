//! Aktualizácia z vydaní na GitHube.
//!
//! Sieť sa použije iba po kliknutí alebo pri zapnutej dennej kontrole. Archív sa pred
//! výmenou overí podľa SHA-256 zo súboru `SHA256SUMS` aj podľa odtlačku z GitHub API.
//! Predpoklad: obe hodnoty pochádzajú z GitHubu, takže chránia pred poškodením a zámenou
//! pri prenose, nie pred ovládnutím samotného účtu, ktorý vydania zverejňuje.

use crate::i18n::pick;
use crate::net::fetch;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::time::Duration;

const API_URL: &str = "https://api.github.com/repos/DracieVajko/taxmath/releases/latest";
const DOWNLOAD_PREFIX: &str = "https://github.com/DracieVajko/taxmath/releases/download/";
pub const RELEASES_PAGE: &str = "https://github.com/DracieVajko/taxmath/releases";
const SUMS: &str = "SHA256SUMS";
/// Súbor, podľa ktorého sa stiahnuté vydanie odlíši od vlastného zostavenia zo zdrojov.
const MARKER: &str = ".taxmath-release";
const WORK_DIR: &str = ".taxmath-update";
const TOP_DIR: &str = "TaxMath";
const BUNDLE: &str = "TaxMath.app";
const MAX_ARCHIVE: u64 = 300 * 1024 * 1024;

#[derive(Debug, Deserialize)]
struct ApiRelease {
    tag_name: String,
    assets: Vec<ApiAsset>,
}

#[derive(Debug, Deserialize)]
struct ApiAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
}

/// Novšie vydanie, ktoré sa dá nainštalovať na tento systém.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    archive_name: String,
    archive_url: String,
    sums_url: String,
    digest: Option<String>,
}

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Názov archívu pre tento systém; `None` = vydania sa preň nezostavujú.
fn archive_name() -> Option<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Some("TaxMath-windows-x64.zip"),
        ("linux", "x86_64") => Some("TaxMath-linux-x64.tar.gz"),
        ("macos", "aarch64") => Some("TaxMath-macos-arm64.tar.gz"),
        ("macos", "x86_64") => Some("TaxMath-macos-x64.tar.gz"),
        _ => None,
    }
}

fn parse_version(text: &str) -> Option<(u32, u32, u32)> {
    let mut parts = text.trim().trim_start_matches('v').split('.').map(|part| part.parse().ok());
    let version = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(version)
}

/// Zistí, či existuje novšie vydanie. `Ok(None)` = aplikácia je aktuálna.
pub fn check() -> Result<Option<Release>, String> {
    let Some(body) = fetch(API_URL, 4 * 1024 * 1024, Duration::from_secs(30))? else { return Ok(None) };
    let name = archive_name().ok_or_else(|| {
        pick("pre tento systém sa vydania nepripravujú", "there are no releases for this system")
    })?;
    newer_release(&body, current_version(), name)
}

fn newer_release(body: &[u8], current: &str, archive: &str) -> Result<Option<Release>, String> {
    let bad = || pick("GitHub vrátil nečakanú odpoveď", "GitHub returned an unexpected answer").to_owned();
    let release: ApiRelease = serde_json::from_slice(body).map_err(|_| bad())?;
    let (Some(latest), Some(own)) = (parse_version(&release.tag_name), parse_version(current)) else {
        return Err(bad());
    };
    if latest <= own {
        return Ok(None);
    }
    let find = |name: &str| {
        release
            .assets
            .iter()
            .find(|asset| asset.name == name && asset.browser_download_url.starts_with(DOWNLOAD_PREFIX))
    };
    let (Some(file), Some(sums)) = (find(archive), find(SUMS)) else {
        return Err(pick(
            "vydanie ešte nemá všetky súbory, skús to neskôr",
            "the release is not complete yet, try again later",
        )
        .to_owned());
    };
    Ok(Some(Release {
        version: release.tag_name.trim_start_matches('v').to_owned(),
        archive_name: file.name.clone(),
        archive_url: file.browser_download_url.clone(),
        sums_url: sums.browser_download_url.clone(),
        digest: file.digest.clone(),
    }))
}

/// Priečinok, v ktorom sa vymieňajú súbory. `None` = aplikácia bola zostavená zo zdrojov.
pub fn install_root() -> Option<PathBuf> {
    root_for(&crate::integration::current_exe())
}

fn root_for(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?;
    if dir.join(MARKER).is_file() {
        return Some(dir.to_owned());
    }
    let contents = dir.parent()?;
    let bundle = contents.parent()?;
    (bundle.file_name()? == BUNDLE && contents.join("Resources").join(MARKER).is_file())
        .then(|| bundle.parent().map(Path::to_owned))
        .flatten()
}

/// Stiahne, overí a vymení súbory. Nová verzia sa použije po reštarte aplikácie.
pub fn install(release: &Release) -> Result<(), String> {
    let root = install_root().ok_or_else(|| {
        pick(
            "táto kópia je zostavená zo zdrojového kódu, aktualizuj ju cez git",
            "this copy was built from source, update it with git",
        )
    })?;
    let gone = || pick("súbor vydania sa nenašiel", "the release file was not found").to_owned();
    let sums = fetch(&release.sums_url, 64 * 1024, Duration::from_secs(30))?.ok_or_else(gone)?;
    let expected = expected_sum(&String::from_utf8_lossy(&sums), &release.archive_name)?;
    let archive = fetch(&release.archive_url, MAX_ARCHIVE, Duration::from_secs(900))?.ok_or_else(gone)?;
    verify(&archive, &expected, release.digest.as_deref())?;
    replace_files(&root, &archive, release.archive_name.ends_with(".zip"))
}

fn expected_sum(sums: &str, name: &str) -> Result<String, String> {
    sums.lines()
        .filter_map(|line| line.split_once(char::is_whitespace))
        .find(|(_, file)| file.trim().trim_start_matches('*') == name)
        .map(|(sum, _)| sum.to_ascii_lowercase())
        .filter(|sum| sum.len() == 64 && sum.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| pick("chýba kontrolný súčet vydania", "the release checksum is missing").to_owned())
}

fn verify(archive: &[u8], expected: &str, digest: Option<&str>) -> Result<(), String> {
    let actual: String = Sha256::digest(archive).iter().map(|byte| format!("{byte:02x}")).collect();
    let api_agrees = digest.and_then(|d| d.strip_prefix("sha256:")).is_none_or(|sum| sum == actual);
    if actual == expected && api_agrees {
        return Ok(());
    }
    Err(pick(
        "kontrolný súčet nesedí, súbor sa nepoužil a nič sa nezmenilo",
        "the checksum does not match; the file was not used and nothing was changed",
    )
    .to_owned())
}

fn unpack(archive: &[u8], zipped: bool, target: &Path) -> Result<(), String> {
    let result = if zipped {
        zip::ZipArchive::new(Cursor::new(archive))
            .and_then(|mut zip| zip.extract(target))
            .map_err(|error| error.to_string())
    } else {
        tar::Archive::new(flate2::read::GzDecoder::new(archive)).unpack(target).map_err(|e| e.to_string())
    };
    result.map_err(|e| format!("{}: {e}", pick("archív sa nedá rozbaliť", "the archive cannot be unpacked")))
}

/// Každú položku vydania vymení premenovaním; pri chybe vráti pôvodné súbory.
/// Súbory, ktoré vo vydaní nie sú (napríklad uložené projekty), sa nedotkne.
fn replace_files(root: &Path, archive: &[u8], zipped: bool) -> Result<(), String> {
    let work = root.join(WORK_DIR);
    let (fresh, old) = (work.join("new"), work.join("old"));
    clean(&work)?;
    let io = |error: std::io::Error| {
        format!("{}: {error}", pick("priečinok aplikácie sa nedá zmeniť", "the app folder cannot be changed"))
    };
    std::fs::create_dir_all(&fresh).map_err(io)?;
    std::fs::create_dir_all(&old).map_err(io)?;
    unpack(archive, zipped, &fresh)?;

    let source = fresh.join(TOP_DIR);
    let mut names = Vec::new();
    for entry in std::fs::read_dir(&source).map_err(io)? {
        let name = entry.map_err(io)?.file_name();
        if !source.join(BUNDLE).exists() || name == BUNDLE {
            names.push(name);
        }
    }
    let mut done: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    let mut swap = || -> std::io::Result<()> {
        for name in &names {
            let (target, backup) = (root.join(name), old.join(name));
            let had_old = target.exists();
            if had_old {
                std::fs::rename(&target, &backup)?;
            }
            done.push((target.clone(), had_old.then_some(backup)));
            std::fs::rename(source.join(name), &target)?;
        }
        Ok(())
    };
    let result = swap();
    if let Err(error) = result {
        for (target, backup) in done.into_iter().rev() {
            if target.exists() {
                let _ = std::fs::rename(&target, fresh.join(target.file_name().unwrap_or_default()));
            }
            if let Some(backup) = backup {
                let _ = std::fs::rename(backup, target);
            }
        }
        return Err(io(error));
    }
    let _ = std::fs::remove_dir_all(&fresh);
    Ok(())
}

fn clean(work: &Path) -> Result<(), String> {
    if work.exists() {
        std::fs::remove_dir_all(work).map_err(|error| format!("{}: {error}", work.display()))?;
    }
    Ok(())
}

/// Odstráni zvyšky predchádzajúcej aktualizácie. Bežiaci exe sa vo Windows zmazať nedá,
/// preto sa to robí až pri ďalšom štarte.
pub fn clean_up_after_update() {
    if let Some(root) = install_root() {
        let _ = clean(&root.join(WORK_DIR));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn body(tag: &str, prefix: &str) -> Vec<u8> {
        let asset = |name: &str| serde_json::json!({"name": name, "browser_download_url": format!("{prefix}{tag}/{name}")});
        serde_json::to_vec(&serde_json::json!({"tag_name": tag, "assets": [asset("a.zip"), asset(SUMS)]}))
            .unwrap()
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("taxmath-update-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn zip_of(files: &[(&str, &str)]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, content) in files {
            writer.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            writer.write_all(content.as_bytes()).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn only_a_newer_version_is_offered() {
        let find = |tag: &str| newer_release(&body(tag, DOWNLOAD_PREFIX), "0.2.0", "a.zip").unwrap();
        assert_eq!(find("v0.10.0").unwrap().version, "0.10.0");
        assert!(find("v0.2.0").is_none());
        assert!(find("v0.1.9").is_none());
        assert!(newer_release(b"{}", "0.2.0", "a.zip").is_err());
    }

    #[test]
    fn files_from_another_address_are_refused() {
        assert!(newer_release(&body("v9.0.0", "https://example.com/"), "0.2.0", "a.zip").is_err());
    }

    #[test]
    fn checksum_must_match_everywhere() {
        let sum = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"; // "abc"
        assert_eq!(expected_sum(&format!("{sum}  a.zip\n"), "a.zip").unwrap(), sum);
        assert!(expected_sum(&format!("{sum}  b.zip\n"), "a.zip").is_err());
        assert!(expected_sum("1234  a.zip", "a.zip").is_err());
        assert!(verify(b"abc", sum, None).is_ok());
        assert!(verify(b"abc", sum, Some(&format!("sha256:{sum}"))).is_ok());
        assert!(verify(b"abc", sum, Some("sha256:00")).is_err());
        assert!(verify(b"abd", sum, None).is_err());
    }

    #[test]
    fn update_replaces_release_files_and_keeps_user_files() {
        let root = temp_dir("swap");
        std::fs::write(root.join("app"), "old").unwrap();
        std::fs::write(root.join("dane-2026.json"), "mine").unwrap();
        let archive = zip_of(&[("TaxMath/app", "new"), ("TaxMath/python/x.py", "1")]);
        replace_files(&root, &archive, true).unwrap();
        assert_eq!(std::fs::read_to_string(root.join("app")).unwrap(), "new");
        assert_eq!(std::fs::read_to_string(root.join("dane-2026.json")).unwrap(), "mine");
        assert!(root.join("python/x.py").is_file());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn broken_or_escaping_archive_changes_nothing() {
        let root = temp_dir("bad");
        std::fs::write(root.join("app"), "old").unwrap();
        assert!(replace_files(&root, b"junk", true).is_err());
        assert!(replace_files(&root, &zip_of(&[("../evil", "x")]), true).is_err());
        assert_eq!(std::fs::read_to_string(root.join("app")).unwrap(), "old");
        assert!(!root.join(WORK_DIR).join("evil").exists() && !root.join("evil").exists());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn source_builds_are_not_overwritten() {
        let root = temp_dir("root");
        let exe = root.join("taxmath");
        assert_eq!(root_for(&exe), None);
        std::fs::write(root.join(MARKER), "").unwrap();
        assert_eq!(root_for(&exe), Some(root.clone()));
        let resources = root.join(BUNDLE).join("Contents/Resources");
        std::fs::create_dir_all(&resources).unwrap();
        std::fs::write(resources.join(MARKER), "").unwrap();
        assert_eq!(root_for(&root.join(BUNDLE).join("Contents/MacOS/TaxMath")), Some(root.clone()));
        std::fs::remove_dir_all(root).unwrap();
    }
}
