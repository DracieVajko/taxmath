//! Nastavenia aplikácie pre tento počítač. S daňovým projektom nesúvisia, preto sú mimo neho.

use crate::i18n;
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const MAX_RECENT: usize = 6;
pub const SCALE_RANGE: std::ops::RangeInclusive<f32> = 0.8..=1.6;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    #[default]
    System,
    Slovak,
    English,
}

impl Language {
    pub fn is_english(self) -> bool {
        match self {
            Self::Slovak => false,
            Self::English => true,
            Self::System => !i18n::system_prefers_slovak(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Accent {
    #[default]
    Green,
    Blue,
    Violet,
    Orange,
    Pink,
    Graphite,
}

impl Accent {
    pub const ALL: [Self; 6] =
        [Self::Green, Self::Blue, Self::Violet, Self::Orange, Self::Pink, Self::Graphite];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppPrefs {
    pub language: Language,
    pub theme: ThemeChoice,
    pub accent: Accent,
    pub scale: f32,
    pub reduced_motion: bool,
    /// Denná kontrola nových verzií; predvolene vypnutá, aplikácia sa sama nepripája.
    pub daily_update_check: bool,
    pub last_update_check: Option<NaiveDate>,
    pub reopen_last: bool,
    pub recent: Vec<PathBuf>,
    pub log_level: String,
    /// Veľkosť okna v bodoch pri mierke 1.
    pub window: Option<[f32; 2]>,
}

impl Default for AppPrefs {
    fn default() -> Self {
        Self {
            language: Language::default(),
            theme: ThemeChoice::default(),
            accent: Accent::default(),
            scale: 1.0,
            reduced_motion: false,
            daily_update_check: false,
            last_update_check: None,
            reopen_last: true,
            recent: Vec::new(),
            log_level: "info".into(),
            window: None,
        }
    }
}

impl AppPrefs {
    fn path() -> Option<PathBuf> {
        Some(crate::integration::prefs_path()?.with_file_name("app.json"))
    }

    /// Chýbajúci alebo poškodený súbor znamená predvolené nastavenia.
    pub fn load() -> Self {
        Self::path().map(|path| Self::load_from(&path)).unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::path().ok_or("no config dir")?)
    }

    fn load_from(path: &Path) -> Self {
        let mut prefs: Self =
            std::fs::read(path).ok().and_then(|data| serde_json::from_slice(&data).ok()).unwrap_or_default();
        prefs.scale = if prefs.scale.is_finite() {
            prefs.scale.clamp(*SCALE_RANGE.start(), *SCALE_RANGE.end())
        } else {
            1.0
        };
        prefs.window = prefs.window.filter(|size| size.iter().all(|side| (200.0..20_000.0).contains(side)));
        prefs
    }

    fn save_to(&self, path: &Path) -> Result<(), String> {
        let data = serde_json::to_vec_pretty(self).map_err(|error| error.to_string())?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|error| error.to_string())?;
        }
        let temporary = path.with_extension("json.tmp");
        std::fs::write(&temporary, data)
            .and_then(|()| std::fs::rename(&temporary, path))
            .map_err(|error| error.to_string())
    }

    /// Posledný projekt je prvý, bez duplicít.
    pub fn remember_project(&mut self, path: &Path) {
        self.recent.retain(|known| known != path);
        self.recent.insert(0, path.to_owned());
        self.recent.truncate(MAX_RECENT);
    }

    pub fn update_check_due(&self, today: NaiveDate) -> bool {
        self.daily_update_check && self.last_update_check != Some(today)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_survives_a_restart_and_bad_file_is_harmless() {
        let dir = std::env::temp_dir().join(format!("taxmath-prefs-{}", std::process::id()));
        let path = dir.join("app.json");
        let mut prefs = AppPrefs {
            language: Language::Slovak,
            theme: ThemeChoice::Dark,
            accent: Accent::Violet,
            scale: 1.25,
            reduced_motion: true,
            daily_update_check: true,
            reopen_last: false,
            window: Some([900.0, 700.0]),
            ..AppPrefs::default()
        };
        prefs.remember_project(Path::new("a.json"));
        prefs.save_to(&path).unwrap();
        assert_eq!(AppPrefs::load_from(&path), prefs);
        std::fs::write(&path, r#"{"scale": 90, "unknown": 1}"#).unwrap();
        assert_eq!(AppPrefs::load_from(&path), AppPrefs { scale: 1.6, ..AppPrefs::default() });
        std::fs::write(&path, "{").unwrap();
        assert_eq!(AppPrefs::load_from(&path), AppPrefs::default());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn recent_projects_have_no_duplicates() {
        let mut prefs = AppPrefs::default();
        for name in ["a", "b", "a", "c", "d", "e", "f", "g"] {
            prefs.remember_project(Path::new(name));
        }
        assert_eq!(prefs.recent.len(), MAX_RECENT);
        assert_eq!(prefs.recent[0], Path::new("g"));
        assert_eq!(prefs.recent.iter().filter(|p| **p == *Path::new("a")).count(), 1);
    }

    #[test]
    fn update_check_runs_at_most_once_a_day_and_only_when_enabled() {
        let day = NaiveDate::from_ymd_opt(2026, 12, 26).unwrap();
        let mut prefs = AppPrefs::default();
        assert!(!prefs.update_check_due(day));
        prefs.daily_update_check = true;
        assert!(prefs.update_check_due(day));
        prefs.last_update_check = Some(day);
        assert!(!prefs.update_check_due(day));
    }
}
