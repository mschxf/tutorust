mod complete;
mod editor;
mod highlight;
mod lessons;
mod progress;
mod runner;

use eframe::egui::{self, Color32, RichText};
use lessons::{Lesson, Mode};
use runner::{CheckKind, CheckResult, Status};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

const GREEN: Color32 = Color32::from_rgb(90, 200, 120);
const RED: Color32 = Color32::from_rgb(240, 100, 100);
const AMBER: Color32 = Color32::from_rgb(230, 180, 70);

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 820.0])
            .with_title("Rust Course"),
        ..Default::default()
    };
    eframe::run_native(
        "Rust Course",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}

struct Running {
    kind: CheckKind,
    lesson_id: String,
    rx: Receiver<CheckResult>,
}

struct App {
    lessons: Vec<Lesson>,
    current: usize,
    progress: progress::Progress,
    code: String,
    editor: editor::EditorState,
    hints_shown: usize,
    result: Option<CheckResult>,
    running: Option<Running>,
    status: String,
    dirty: bool,
    last_save: Instant,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let lessons = lessons::all();
        let progress = progress::Progress::load();
        let current = lessons
            .iter()
            .position(|l| !progress.passed.contains(l.id))
            .unwrap_or(0);
        let code = progress
            .code
            .get(lessons[current].id)
            .cloned()
            .unwrap_or_else(|| lessons[current].starter.to_string());
        Self {
            lessons,
            current,
            progress,
            code,
            editor: editor::EditorState::default(),
            hints_shown: 0,
            result: None,
            running: None,
            status: String::new(),
            dirty: false,
            last_save: Instant::now(),
        }
    }

    fn save(&mut self) {
        let id = self.lessons[self.current].id.to_string();
        self.progress.code.insert(id, self.code.clone());
        self.progress.save();
        self.dirty = false;
        self.last_save = Instant::now();
    }

    fn select(&mut self, i: usize) {
        if i == self.current {
            return;
        }
        self.save();
        self.current = i;
        self.code = self
            .progress
            .code
            .get(self.lessons[i].id)
            .cloned()
            .unwrap_or_else(|| self.lessons[i].starter.to_string());
        self.hints_shown = 0;
        self.result = None;
        self.status.clear();
        self.editor = editor::EditorState::default();
    }

    fn start(&mut self, ctx: &egui::Context, kind: CheckKind) {
        if self.running.is_some() {
            return;
        }
        self.save();
        let lesson = self.lessons[self.current].clone();
        let code = self.code.clone();
        let (tx, rx) = channel();
        let ctx2 = ctx.clone();
        self.running = Some(Running { kind, lesson_id: lesson.id.to_string(), rx });
        self.status.clear();
        std::thread::spawn(move || {
            let result = runner::run(&lesson, &code, kind);
            let _ = tx.send(result);
            ctx2.request_repaint();
        });
    }

    fn poll(&mut self) {
        let Some(running) = &self.running else { return };
        match running.rx.try_recv() {
            Ok(result) => {
                if result.kind == CheckKind::Tests && result.status == Status::Passed {
                    self.progress.passed.insert(result.lesson_id.clone());
                    self.progress.save();
                }
                if result.lesson_id == self.lessons[self.current].id {
                    self.result = Some(result);
                }
                self.running = None;
            }
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => {
                self.status = "The checker stopped unexpectedly.".into();
                self.running = None;
            }
        }
    }

    fn format_code(&mut self) {
        match runner::format_code(&self.code) {
            Ok(formatted) => {
                if formatted != self.code {
                    self.code = formatted;
                    self.dirty = true;
                    self.status = "Formatted with rustfmt.".into();
                } else {
                    self.status = "Already formatted.".into();
                }
            }
            Err(e) => self.status = e,
        }
    }

    // ------------------------------------------------------------------ panels

    fn lesson_list(&mut self, ui: &mut egui::Ui) {
        let total = self.lessons.len();
        let done = self
            .lessons
            .iter()
            .filter(|l| self.progress.passed.contains(l.id))
            .count();
        ui.add_space(4.0);
        ui.add(
            egui::ProgressBar::new(done as f32 / total as f32)
                .text(format!("{done}/{total} lessons complete")),
        );
        ui.separator();

        let mut pick = None;
        let mut last_stage: &str = "";
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (i, l) in self.lessons.iter().enumerate() {
                if l.stage != last_stage {
                    ui.add_space(8.0);
                    ui.strong(l.stage);
                    last_stage = l.stage;
                }
                let mark = if self.progress.passed.contains(l.id) { "[x]" } else { "[ ]" };
                if ui
                    .selectable_label(i == self.current, format!("{mark} {}", l.title))
                    .clicked()
                {
                    pick = Some(i);
                }
            }
        });
        if let Some(i) = pick {
            self.select(i);
        }
    }

    fn instructions(&mut self, ui: &mut egui::Ui) {
        let lesson = self.lessons[self.current].clone();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.heading(lesson.title);
            ui.weak(lesson.stage);
            ui.add_space(4.0);
            render_text(ui, lesson.text);
            ui.separator();

            let total = lesson.hints.len();
            ui.horizontal(|ui| {
                let label = format!("Hint ({}/{})", self.hints_shown, total);
                if ui
                    .add_enabled(self.hints_shown < total, egui::Button::new(label))
                    .clicked()
                {
                    self.hints_shown += 1;
                }
                if ui.button("Reset code").clicked() {
                    self.code = lesson.starter.to_string();
                    self.dirty = true;
                }
            });
            for h in lesson.hints.iter().take(self.hints_shown) {
                ui.label(format!("Hint: {h}"));
            }
            ui.add_space(6.0);
            ui.collapsing("Show reference solution (try first!)", |ui| {
                code_block(ui, lesson.solution);
                if ui.button("Replace my code with the solution").clicked() {
                    self.code = lesson.solution.to_string();
                    self.dirty = true;
                }
            });
        });
    }

    fn output_panel(&mut self, ui: &mut egui::Ui) {
        let is_cargo = matches!(self.lessons[self.current].mode, Mode::Cargo(_));
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            if let Some(run) = &self.running {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(format!("Running {}...", run.kind.name()));
                });
                if is_cargo {
                    ui.weak("The first run of a stage downloads and compiles crates; this can take a few minutes.");
                }
                return;
            }
            let Some(r) = &self.result else {
                ui.weak("Press Check (Ctrl+Enter) to run this lesson's tests. Clippy gives style advice, Format runs rustfmt.");
                return;
            };
            let color = match r.status {
                Status::Passed => GREEN,
                Status::Failed => AMBER,
                Status::CompileError => RED,
                Status::Problem => RED,
            };
            ui.colored_label(color, RichText::new(&r.headline).strong().size(16.0));
            for t in &r.tests {
                ui.horizontal(|ui| {
                    ui.colored_label(if t.ok { GREEN } else { RED }, if t.ok { "PASS" } else { "FAIL" });
                    ui.label(t.name.as_str());
                });
                if !t.ok && !t.detail.is_empty() {
                    ui.indent(("detail", &t.name), |ui| {
                        ui.label(RichText::new(t.detail.as_str()).monospace().color(Color32::from_rgb(230, 160, 160)));
                    });
                }
            }
            if !r.output.trim().is_empty() && (r.status != Status::Passed || r.kind == CheckKind::Clippy) {
                ui.add_space(4.0);
                ui.collapsing(
                    "Compiler / tool output",
                    |ui| {
                        ui.label(RichText::new(r.output.as_str()).monospace());
                    },
                );
            }
        });
    }

    fn editor_area(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let busy = self.running.is_some();
        let mut run: Option<CheckKind> = None;
        let mut fmt = false;
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!busy, egui::Button::new("Check (Ctrl+Enter)"))
                .clicked()
            {
                run = Some(CheckKind::Tests);
            }
            if ui.add_enabled(!busy, egui::Button::new("Clippy")).clicked() {
                run = Some(CheckKind::Clippy);
            }
            if ui.button("Format").clicked() {
                fmt = true;
            }
            ui.separator();
            ui.weak(self.status.as_str());
        });
        ui.weak("Tab: accept suggestion / indent   Up/Down: choose   Esc: close   Ctrl+Space: suggest");
        if fmt {
            self.format_code();
        }
        if let Some(k) = run {
            self.start(ctx, k);
        }

        let err_lines = self
            .result
            .as_ref()
            .map(|r| r.error_lines.clone())
            .unwrap_or_default();
        if editor::show(ui, &mut self.editor, &mut self.code, &err_lines) {
            self.dirty = true;
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll();

        // Global shortcut, consumed before the editor can treat Enter as a newline.
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter)) {
            self.start(&ctx, CheckKind::Tests);
        }
        if self.dirty && self.last_save.elapsed() > Duration::from_secs(2) {
            self.save();
        }

        egui::SidePanel::left("lessons")
            .default_width(250.0)
            .show_inside(ui, |ui| self.lesson_list(ui));
        egui::SidePanel::left("instructions")
            .default_width(430.0)
            .resizable(true)
            .show_inside(ui, |ui| self.instructions(ui));
        egui::TopBottomPanel::bottom("output")
            .resizable(true)
            .default_height(230.0)
            .show_inside(ui, |ui| self.output_panel(ui));
        egui::CentralPanel::default().show_inside(ui, |ui| self.editor_area(ui, &ctx));
    }
}

// ---------------------------------------------------------------------- tiny text renderer

fn code_block(ui: &mut egui::Ui, code: &str) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.label(RichText::new(code.trim_end()).monospace());
    });
}

/// Lines starting with "# " are headings, "- " bullets; ``` fences are code blocks.
fn render_text(ui: &mut egui::Ui, text: &str) {
    let mut in_code = false;
    let mut buf = String::new();
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            if in_code {
                code_block(ui, &buf);
                buf.clear();
            }
            in_code = !in_code;
            continue;
        }
        if in_code {
            buf.push_str(line);
            buf.push('\n');
        } else if let Some(h) = line.strip_prefix("# ") {
            ui.add_space(6.0);
            ui.label(RichText::new(h).strong().size(16.0));
        } else if line.trim().is_empty() {
            ui.add_space(4.0);
        } else {
            ui.label(line);
        }
    }
}
