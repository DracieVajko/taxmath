//! Asistent: otázky k výsledku cez službu, ktorú si používateľ sám zvolí.

use crate::app::{App, ChatLine};
use crate::jobs::Task;
use crate::theme::{GAP, bold, colors, text};
use crate::widgets::{
    Icon, Kind, Tone, banner, button, button_enabled, card, field_label, heading, help, icon_button, label,
    titled_card,
};
use crate::words::{tr, trf, yes_no};
use eframe::egui::{self, Align, CornerRadius, Layout, Margin, Ui};
use taxmath_core::sk::ForeignIncome;
use taxmath_core::{Decimal, euro};

const DOCUMENT_TYPES: [&str; 7] = ["pdf", "xlsx", "csv", "md", "txt", "json", "xml"];

impl App {
    pub fn assistant_page(&mut self, ui: &mut Ui) {
        let host = host_of(&self.project.settings.agent.base_url);
        let ready = is_local(&host) || self.has_key();
        if !ready {
            banner(
                ui,
                Tone::Info,
                tr("Asistent zatiaľ nie je pripojený", "The assistant is not connected yet"),
                tr(
                    "Je nepovinný. Na výpočet dane ho nepotrebuješ.",
                    "It is optional. You do not need it to calculate the tax.",
                ),
                None,
            );
            ui.add_space(GAP);
            self.connection_card(ui);
            ui.add_space(GAP);
        }
        self.chat_card(ui, ready, &host);
        ui.add_space(GAP);
        self.documents_card(ui);
        if ready {
            ui.add_space(GAP);
            self.connection_card(ui);
        }
    }

    fn has_key(&self) -> bool {
        !self.api_key.trim().is_empty() || environment_key()
    }

    fn chat_card(&mut self, ui: &mut Ui, ready: bool, host: &str) {
        let mut send = false;
        card(ui, |ui| {
            heading(ui, tr("Rozhovor", "Conversation"));
            if self.chat.is_empty() {
                help(ui, tr("Skús napríklad:", "Try for example:"));
                ui.horizontal_wrapped(|ui| {
                    for prompt in [
                        tr("Prečo mi vyšla táto daň?", "Why is my tax this amount?"),
                        tr("Čo je oslobodenie po roku držby?", "What is the one-year exemption?"),
                        tr("Čo mám ešte skontrolovať?", "What should I still check?"),
                    ] {
                        if button(ui, prompt, Kind::Secondary).clicked() {
                            self.chat_input = prompt.to_owned();
                        }
                    }
                });
            }
            for line in &self.chat {
                message(ui, line);
            }
            let waiting = self.jobs.runs(Task::Chat);
            if waiting {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(
                        text(tr("Čakám na odpoveď…", "Waiting for the answer…"), 13.5).color(colors().muted),
                    );
                });
            }
            ui.add_space(GAP / 2.0);
            let hint = tr("Napíš otázku", "Write a question");
            let field = egui::TextEdit::multiline(&mut self.chat_input)
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .margin(Margin::symmetric(10, 8))
                .hint_text(hint)
                .return_key(egui::KeyboardShortcut::new(egui::Modifiers::SHIFT, egui::Key::Enter));
            let input = ui.add(field);
            input.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::TextEdit, true, hint));
            let enter =
                input.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift);
            let can_send = ready && !waiting && !self.chat_input.trim().is_empty();
            ui.horizontal_wrapped(|ui| {
                let clicked = button_enabled(ui, can_send, tr("Poslať", "Send"), Kind::Primary).clicked();
                send = clicked || (enter && can_send);
                if !self.chat.is_empty()
                    && button(ui, tr("Začať odznova", "Start over"), Kind::Quiet).clicked()
                {
                    self.chat.clear();
                }
            });
            help(
                ui,
                &trf!(
                    "Odoslaním pôjde otázka, súhrn výsledku a pridané dokumenty na {host}.",
                    "Sending passes the question, the result summary and the added documents to {host}."
                ),
            );
        });
        if send {
            self.send_question(&ui.ctx().clone());
        }
    }

    fn documents_card(&mut self, ui: &mut Ui) {
        titled_card(ui, tr("Dokumenty", "Documents"), |ui| {
            help(
                ui,
                tr(
                    "Asistent dostane iba dokumenty z tohto zoznamu.",
                    "The assistant receives only the documents on this list.",
                ),
            );
            let mut remove = None;
            for (index, path) in self.project.settings.agent.docs.iter().enumerate() {
                let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if icon_button(ui, Icon::Close, &trf!("Odobrať {name}", "Remove {name}")).clicked() {
                            remove = Some(index);
                        }
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.add(egui::Label::new(bold(&name, 13.5)).truncate());
                            if !path.is_file() {
                                let missing = tr("súbor sa nenašiel", "file not found");
                                ui.label(text(missing, 12.5).color(colors().bad));
                            }
                        });
                    });
                });
            }
            if let Some(index) = remove {
                self.project.settings.agent.docs.remove(index);
                self.dirty = true;
            }
            if button(ui, tr("Pridať dokument", "Add a document"), Kind::Secondary).clicked() {
                let dialog = rfd::FileDialog::new().add_filter(tr("Dokumenty", "Documents"), &DOCUMENT_TYPES);
                for path in dialog.pick_files().unwrap_or_default() {
                    if !self.project.settings.agent.docs.contains(&path) {
                        self.project.settings.agent.docs.push(path);
                        self.dirty = true;
                    }
                }
            }
        });
    }

    fn connection_card(&mut self, ui: &mut Ui) {
        titled_card(ui, tr("Pripojenie", "Connection"), |ui| {
            let before = self.project.settings.agent.clone();
            let agent = &mut self.project.settings.agent;
            ui.horizontal_wrapped(|ui| {
                ui.label(text(tr("Vyplniť pre:", "Fill in for:"), 13.5).color(colors().muted));
                for (name, url, model) in [
                    ("OpenAI", "https://api.openai.com/v1", "gpt-4o-mini"),
                    (
                        tr("Server v tomto počítači", "Server on this computer"),
                        "http://localhost:8000/v1",
                        "local-model",
                    ),
                ] {
                    if button(ui, name, Kind::Secondary).clicked() {
                        (agent.base_url, agent.model) = (url.to_owned(), model.to_owned());
                    }
                }
            });
            for (title, value, password) in [
                (tr("Adresa služby", "Service address"), &mut agent.base_url, false),
                (tr("Model", "Model"), &mut agent.model, false),
                (tr("API kľúč", "API key"), &mut self.api_key, true),
            ] {
                field_label(ui, title);
                let field = egui::TextEdit::singleline(value)
                    .password(password)
                    .desired_width(ui.available_width().min(440.0))
                    .margin(Margin::symmetric(10, 8));
                ui.add(field)
                    .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::TextEdit, true, title));
            }
            help(
                ui,
                if environment_key() && self.api_key.trim().is_empty() {
                    tr(
                        "Použije sa kľúč z premennej prostredia.",
                        "The key from the environment variable will be used.",
                    )
                } else {
                    tr(
                        "Kľúč sa nikam neukladá, po zavretí aplikácie ho treba zadať znova.",
                        "The key is not stored anywhere; enter it again after closing the app.",
                    )
                },
            );
            let url = &self.project.settings.agent.base_url;
            if !url.starts_with("https://") && !is_local(&host_of(url)) {
                let warning = tr("Adresa musí začínať https://", "The address must start with https://");
                label(ui, text(warning, 12.5).color(colors().bad));
            }
            if self.project.settings.agent != before {
                self.dirty = true;
            }
        });
    }

    fn send_question(&mut self, ctx: &egui::Context) {
        let question = std::mem::take(&mut self.chat_input).trim().to_owned();
        self.chat.push(ChatLine { from_user: true, text: question });
        let messages: Vec<_> = self
            .chat
            .iter()
            .map(|line| {
                let role = if line.from_user { "user" } else { "assistant" };
                serde_json::json!({ "role": role, "content": line.text })
            })
            .collect();
        let agent = &self.project.settings.agent;
        let request = serde_json::json!({
            "endpoint": agent.base_url,
            "model": agent.model,
            "api_key": self.api_key.trim(),
            "docs": agent.docs.iter().map(|path| path.to_string_lossy()).collect::<Vec<_>>(),
            "context": self.report_summary(),
            "messages": messages,
        });
        self.jobs.ask(ctx, request.to_string().into_bytes());
    }

    fn report_summary(&self) -> String {
        let Some(report) = &self.report else {
            return tr("Výsledok ešte nie je vypočítaný.", "The result is not calculated yet.").to_owned();
        };
        let sum = |rows: &[ForeignIncome], field: fn(&ForeignIncome) -> Decimal| {
            euro(rows.iter().map(field).sum::<Decimal>())
        };
        let mut lines = vec![
            trf!("Rok {}, daňový rezident SR", "Year {}, Slovak tax resident", report.year),
            trf!("Daň z investícií: {}", "Investment tax: {}", euro(report.tax_total)),
            trf!(
                "Odhad zdravotného poistenia: {}",
                "Estimated health insurance: {}",
                euro(report.health_estimate)
            ),
            trf!(
                "Povinnosť podať priznanie: {} (príjmy {}, hranica {})",
                "Duty to file: {} (income {}, threshold {})",
                yes_no(report.must_file),
                euro(report.gross_taxable_income),
                euro(report.filing_threshold)
            ),
            trf!(
                "Dividendy: hrubé {}, doplatok {}",
                "Dividends: gross {}, due {}",
                sum(&report.dividends, |r| r.gross),
                sum(&report.dividends, |r| r.due)
            ),
            trf!(
                "Úroky a výplaty § 7: hrubé {}, doplatok {}",
                "Interest and payouts § 7: gross {}, due {}",
                sum(&report.capital, |r| r.gross),
                sum(&report.capital, |r| r.due)
            ),
        ];
        for (name, category) in [
            (tr("Cenné papiere do roka", "Securities up to one year"), &report.securities),
            (
                tr("Cenné papiere nad rok, oslobodené", "Securities over one year, exempt"),
                &report.securities_exempt,
            ),
            (tr("Deriváty", "Derivatives"), &report.derivatives),
            (tr("Krypto", "Crypto"), &report.crypto),
        ] {
            lines.push(trf!(
                "{name}: príjmy {}, výdavky {}, základ {}",
                "{name}: income {}, expenses {}, base {}",
                euro(category.income),
                euro(category.expense),
                euro(category.base)
            ));
        }
        lines.extend(report.issues.iter().map(|issue| issue.text.clone()));
        lines.join("\n")
    }
}

fn message(ui: &mut Ui, line: &ChatLine) {
    let c = colors();
    let (fill, align) = if line.from_user { (c.accent_soft, Align::Max) } else { (c.soft, Align::Min) };
    let width = ui.available_width() * 0.85;
    ui.with_layout(Layout::top_down(align), |ui| {
        ui.set_max_width(width);
        egui::Frame::new()
            .fill(fill)
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(12, 9))
            .show(ui, |ui| {
                // Odpoveď si používateľ môže označiť a skopírovať.
                ui.add(egui::Label::new(text(&line.text, 14.0)).wrap().selectable(true).halign(Align::Min));
            });
    });
}

fn environment_key() -> bool {
    ["TAXMATH_API_KEY", "OPENAI_API_KEY"]
        .iter()
        .any(|name| std::env::var_os(name).is_some_and(|v| !v.is_empty()))
}

pub fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.split('/').next().unwrap_or(rest).to_owned()
}

fn is_local(host: &str) -> bool {
    let name = if host.starts_with('[') {
        host.split_once(']').map_or(host, |(name, _)| name).trim_start_matches('[')
    } else {
        host.split(':').next().unwrap_or(host)
    };
    matches!(name, "localhost" | "127.0.0.1" | "::1")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_this_computer_counts_as_local() {
        for url in ["http://localhost:8000/v1", "http://127.0.0.1/v1", "http://[::1]:80/v1"] {
            assert!(is_local(&host_of(url)), "{url}");
        }
        for url in
            ["http://localhost.example.com/", "https://api.openai.com/v1", "http://127.0.0.1.evil.test/"]
        {
            assert!(!is_local(&host_of(url)), "{url}");
        }
    }
}
