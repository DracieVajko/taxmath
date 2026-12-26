//! Práca na pozadí, aby okno počas importu alebo sťahovania nezamrzlo.

use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use taxmath_core::model::Statement;
use taxmath_core::update::{self, Release};
use taxmath_core::{importer, integration, net};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Task {
    Import,
    Rates,
    Export,
    Chat,
    UpdateCheck,
    UpdateInstall,
}

pub enum Done {
    Imported { file: String, result: Result<Statement, String> },
    Rates(Result<PathBuf, String>),
    Exported(Result<PathBuf, String>),
    Chat(Result<String, String>),
    UpdateChecked { asked: bool, result: Result<Option<Release>, String> },
    UpdateInstalled(Result<(), String>),
}

pub struct Jobs {
    sender: Sender<(Task, Done)>,
    receiver: Receiver<(Task, Done)>,
    running: Vec<Task>,
}

impl Default for Jobs {
    fn default() -> Self {
        let (sender, receiver) = channel();
        Self { sender, receiver, running: Vec::new() }
    }
}

impl Jobs {
    pub fn runs(&self, task: Task) -> bool {
        self.running.contains(&task)
    }

    pub fn finished(&mut self) -> Vec<Done> {
        let done: Vec<(Task, Done)> = self.receiver.try_iter().collect();
        for (task, _) in &done {
            if let Some(position) = self.running.iter().position(|running| running == task) {
                self.running.swap_remove(position);
            }
        }
        done.into_iter().map(|(_, result)| result).collect()
    }

    fn spawn(&mut self, ctx: &egui::Context, task: Task, work: impl FnOnce() -> Done + Send + 'static) {
        self.running.push(task);
        let (sender, ctx) = (self.sender.clone(), ctx.clone());
        std::thread::spawn(move || {
            // Prijímač zanikne iba pri zatvorení okna, vtedy výsledok netreba.
            let _ = sender.send((task, work()));
            ctx.request_repaint();
        });
    }

    pub fn import(&mut self, ctx: &egui::Context, path: PathBuf) {
        self.spawn(ctx, Task::Import, move || {
            let file = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let result = importer::import_statement(&path).map_err(|e| e.to_string());
            Done::Imported { file, result }
        });
    }

    pub fn download_rates(&mut self, ctx: &egui::Context) {
        self.spawn(ctx, Task::Rates, || {
            let target = cached_rates();
            Done::Rates(net::download_rates(&target).map(|()| target))
        });
    }

    pub fn export(&mut self, ctx: &egui::Context, report_json: Vec<u8>, target: PathBuf) {
        self.spawn(ctx, Task::Export, move || {
            let result = importer::export_xlsx(&report_json, &target);
            Done::Exported(result.map(|()| target).map_err(|e| e.to_string()))
        });
    }

    pub fn ask(&mut self, ctx: &egui::Context, request_json: Vec<u8>) {
        self.spawn(ctx, Task::Chat, move || {
            Done::Chat(importer::chat(&request_json).map_err(|e| e.to_string()))
        });
    }

    /// `asked` = používateľ klikol; pri dennej kontrole sa neúspech iba zapíše do logu.
    pub fn check_update(&mut self, ctx: &egui::Context, asked: bool) {
        self.spawn(ctx, Task::UpdateCheck, move || Done::UpdateChecked { asked, result: update::check() });
    }

    pub fn install_update(&mut self, ctx: &egui::Context, release: Release) {
        self.spawn(ctx, Task::UpdateInstall, move || Done::UpdateInstalled(update::install(&release)));
    }
}

/// Naposledy stiahnuté kurzy ECB, spoločné pre všetky projekty.
pub fn cached_rates() -> PathBuf {
    integration::data_dir().join("eurofxref-hist.csv")
}
