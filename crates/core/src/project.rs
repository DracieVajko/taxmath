//! Uložený stav práce: výpisy, nastavenia a ručné opravy.

use crate::i18n::pick;
use crate::model::{Asset, Statement};
use crate::sk::Settings;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

pub const PROJECT_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Override {
    pub asset: Option<Asset>,
    /// `Some(false)` = papier nie je na regulovanom trhu, ročné oslobodenie neplatí.
    pub regulated_market: Option<bool>,
    /// Dvojpísmenový kód štátu zdroja dividend.
    #[serde(default)]
    pub country: Option<String>,
}

pub type Overrides = BTreeMap<String, Override>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub version: u32,
    pub settings: Settings,
    #[serde(default)]
    pub overrides: Overrides,
    #[serde(default)]
    pub statements: Vec<Statement>,
    #[serde(default)]
    pub rates_file: Option<PathBuf>,
}

impl Default for Project {
    fn default() -> Self {
        Self {
            version: PROJECT_VERSION,
            settings: Settings::default(),
            overrides: Overrides::new(),
            statements: Vec::new(),
            rates_file: None,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    #[error("{}: {}", pick("súbor projektu", "project file"), .0)]
    Io(#[from] std::io::Error),
    #[error("{}: {}", pick("súbor projektu má neplatný obsah", "the project file is not valid"), .0)]
    Json(#[from] serde_json::Error),
    #[error("{} {}", pick("projekt vytvorila iná verzia aplikácie, formát", "the project was made by another app version, format"), .0)]
    Version(u32),
}

impl Project {
    pub fn load(path: &Path) -> Result<Self, ProjectError> {
        let mut project: Self = serde_json::from_slice(&std::fs::read(path)?)?;
        if project.version != PROJECT_VERSION {
            return Err(ProjectError::Version(project.version));
        }
        // Relatívna cesta ku kurzom platí od priečinka projektu.
        if let (Some(rates), Some(dir)) = (&mut project.rates_file, path.parent()) {
            *rates = dir.join(&*rates);
        }
        Ok(project)
    }

    /// Zapíše najprv vedľajší súbor, aby prerušený zápis nezničil pôvodný projekt.
    pub fn save(&self, path: &Path) -> Result<(), ProjectError> {
        let temporary = path.with_extension("json.tmp");
        let mut file = std::fs::File::create(&temporary)?;
        file.write_all(&serde_json::to_vec_pretty(self)?)?;
        file.sync_all()?;
        std::fs::rename(&temporary, path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_relative_rates() {
        let dir = std::env::temp_dir().join(format!("taxmath-project-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("p.json");
        let project = Project { rates_file: Some("kurzy.csv".into()), ..Project::default() };
        project.save(&path).unwrap();
        let loaded = Project::load(&path).unwrap();
        assert_eq!(loaded.rates_file, Some(dir.join("kurzy.csv")));
        assert_eq!(loaded.settings, project.settings);
        std::fs::write(&path, "{\"version\":99,\"settings\":{}}").unwrap();
        assert!(matches!(Project::load(&path), Err(ProjectError::Version(99))));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
