//! Sťahovanie zo siete: iba HTTPS, s limitom veľkosti a časom. Certifikáty overuje systém.

use crate::i18n::pick;
use std::io::{Cursor, Read};
use std::path::Path;
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig};

const ECB_URL: &str = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-hist.zip";
const ECB_FILE: &str = "eurofxref-hist.csv";
const ECB_LIMIT: u64 = 50 * 1024 * 1024;

fn agent(timeout: Duration) -> ureq::Agent {
    let tls = TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).build();
    ureq::Agent::config_builder()
        .https_only(true)
        .timeout_global(Some(timeout))
        .timeout_connect(Some(Duration::from_secs(20)))
        .user_agent(concat!("TaxMath/", env!("CARGO_PKG_VERSION")))
        .tls_config(tls)
        .build()
        .into()
}

/// Stiahne celý obsah do pamäte. `Ok(None)` = server vrátil 404.
pub(crate) fn fetch(url: &str, limit: u64, timeout: Duration) -> Result<Option<Vec<u8>>, String> {
    match agent(timeout).get(url).call() {
        Ok(mut response) => {
            let body = response.body_mut().with_config().limit(limit).read_to_vec();
            body.map(Some).map_err(|error| network_error(&error))
        }
        Err(ureq::Error::StatusCode(404)) => Ok(None),
        Err(error) => Err(network_error(&error)),
    }
}

fn network_error(error: &ureq::Error) -> String {
    format!(
        "{} ({error})",
        pick(
            "spojenie sa nepodarilo, skontroluj internet",
            "the connection failed, check your internet access"
        )
    )
}

/// Stiahne historické denné kurzy ECB a uloží ich ako CSV.
pub fn download_rates(target: &Path) -> Result<(), String> {
    let archive = fetch(ECB_URL, ECB_LIMIT, Duration::from_secs(90))?.ok_or_else(|| {
        pick("ECB súbor s kurzami neposkytla", "the ECB did not provide the rates").to_owned()
    })?;
    let data = rates_from_zip(&archive)?;
    crate::fx::FxTable::from_ecb_csv(data.as_slice()).map_err(|error| error.to_string())?;
    if let Some(dir) = target.parent() {
        std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    }
    let temporary = target.with_extension("csv.tmp");
    std::fs::write(&temporary, data)
        .and_then(|()| std::fs::rename(&temporary, target))
        .map_err(|error| error.to_string())
}

fn rates_from_zip(archive: &[u8]) -> Result<Vec<u8>, String> {
    let bad = || pick("neočakávaný obsah súboru ECB", "unexpected content of the ECB file").to_owned();
    let mut zip = zip::ZipArchive::new(Cursor::new(archive)).map_err(|_| bad())?;
    let file = zip.by_name(ECB_FILE).map_err(|_| bad())?;
    let mut data = Vec::new();
    file.take(ECB_LIMIT + 1).read_to_end(&mut data).map_err(|_| bad())?;
    if data.len() as u64 > ECB_LIMIT || !data.starts_with(b"Date,") {
        return Err(bad());
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn zip_with(name: &str, content: &[u8]) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        writer.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        writer.write_all(content).unwrap();
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn only_the_expected_file_is_accepted() {
        assert!(rates_from_zip(&zip_with(ECB_FILE, b"Date,USD\n2025-01-03,1.1\n")).is_ok());
        assert!(rates_from_zip(&zip_with("other.csv", b"Date,USD\n")).is_err());
        assert!(rates_from_zip(&zip_with(ECB_FILE, b"<html>")).is_err());
        assert!(rates_from_zip(b"not a zip").is_err());
    }

    #[test]
    fn plain_http_is_refused() {
        assert!(fetch("http://example.com/", 10, Duration::from_secs(5)).is_err());
    }
}
