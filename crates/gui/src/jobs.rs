//! Práca na pozadí, aby okno počas importu nezamrzlo.

use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use taxmath_core::importer;
use taxmath_core::model::Statement;

pub enum Done {
    Imported { file: String, result: Result<Statement, String> },
    Rates(Result<PathBuf, String>),
    Exported(Result<PathBuf, String>),
    Chat(Result<String, String>),
    Update(Result<String, String>),
}

pub struct Jobs {
    sender: Sender<Done>,
    receiver: Receiver<Done>,
    running: usize,
}

impl Default for Jobs {
    fn default() -> Self {
        let (sender, receiver) = channel();
        Self { sender, receiver, running: 0 }
    }
}

impl Jobs {
    pub fn busy(&self) -> bool {
        self.running > 0
    }

    pub fn finished(&mut self) -> Vec<Done> {
        let done: Vec<Done> = self.receiver.try_iter().collect();
        self.running -= done.len();
        done
    }

    fn spawn(&mut self, ctx: &egui::Context, work: impl FnOnce() -> Done + Send + 'static) {
        self.running += 1;
        let (sender, ctx) = (self.sender.clone(), ctx.clone());
        std::thread::spawn(move || {
            // Prijímač zanikne iba pri zatvorení okna, vtedy výsledok netreba.
            let _ = sender.send(work());
            ctx.request_repaint();
        });
    }

    pub fn import(&mut self, ctx: &egui::Context, path: PathBuf) {
        self.spawn(ctx, move || {
            let file = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let result = importer::import_statement(&path).map_err(|e| e.to_string());
            Done::Imported { file, result }
        });
    }

    pub fn download_rates(&mut self, ctx: &egui::Context) {
        self.spawn(ctx, || Done::Rates(download_rates()));
    }

    pub fn update(&mut self, ctx: &egui::Context, root: PathBuf) {
        self.spawn(ctx, move || Done::Update(importer::update(&root).map_err(|e| e.to_string())));
    }

    pub fn ask(&mut self, ctx: &egui::Context, request_json: Vec<u8>) {
        self.spawn(ctx, move || Done::Chat(importer::chat(&request_json).map_err(|e| e.to_string())));
    }

    pub fn export(&mut self, ctx: &egui::Context, report_json: Vec<u8>, target: PathBuf) {
        self.spawn(ctx, move || {
            let result = importer::export_xlsx(&report_json, &target);
            Done::Exported(result.map(|()| target).map_err(|e| e.to_string()))
        });
    }
}

fn download_rates() -> Result<PathBuf, String> {
    let dir = data_dir().ok_or("nenašiel sa priečinok pre dáta aplikácie")?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let target = dir.join("eurofxref-hist.csv");
    importer::download_rates(&target).map_err(|e| e.to_string())?;
    Ok(target)
}

fn data_dir() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
    } else if cfg!(target_os = "macos") {
        PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support")
    } else if let Some(dir) = std::env::var_os("XDG_DATA_HOME") {
        dir.into()
    } else {
        PathBuf::from(std::env::var_os("HOME")?).join(".local/share")
    };
    Some(base.join("taxmath"))
}
