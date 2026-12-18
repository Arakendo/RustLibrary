use eframe::egui;
use rustlibrary_corpus_ui::{
    application::Application, desktop, model::IntentBatch, worker::Worker,
};
use std::time::Duration;

struct Host {
    project: Application,
    intents: IntentBatch,
    worker: Worker,
    theme: rustlibrary_corpus_ui::theme::ThemeSession,
    catalogs: rustlibrary_corpus_ui::localization::CatalogFiles,
}
impl eframe::App for Host {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        for intent in self.intents.begin(desktop::frame_id(ctx)) {
            if let rustlibrary_corpus_ui::model::Intent::CopyValue(id) = intent {
                if let Some(value) = self.project.copy_value(id) {
                    ctx.copy_text(value);
                }
            } else {
                self.project.intent(intent);
            }
        }
        if ctx.output(|o| o.num_completed_passes) == 0 {
            self.project.pump(&mut self.worker);
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F8)) {
                if let Some(candidate) = self.catalogs.reload() {
                    self.project.install_catalog(candidate);
                }
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F9)) {
                self.project.install_catalog(Default::default());
                self.catalogs.diagnostic = None;
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F7)) {
                self.project.set_locale(self.project.locale().next());
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F5)) {
                self.theme.reload();
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::F6)) {
                self.theme.reset();
            }
        }
        let diagnostics = [
            self.theme
                .diagnostic
                .as_ref()
                .map(|e| format!("Theme: {e} (F5 reload; F6 reset)")),
            self.catalogs
                .diagnostic
                .as_ref()
                .map(|e| format!("Catalog: {e} (F8 reload; F9 reset)")),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n");
        if !diagnostics.is_empty() {
            egui::TopBottomPanel::bottom("theme-diagnostic")
                .frame(
                    egui::Frame::default()
                        .fill(egui::Color32::BLACK)
                        .inner_margin(8),
                )
                .show(ctx, |ui| {
                    ui.label(egui::RichText::new(&diagnostics).color(egui::Color32::WHITE));
                });
        }
        for intent in desktop::render_themed(ctx, &self.project.view(), &self.theme.active) {
            self.intents.push(intent);
        }
        if let Some(intent) = desktop::window_close(ctx, self.project.should_close()) {
            self.intents.push(intent);
        }
        ctx.request_repaint_after(Duration::from_millis(30));
    }
}
fn main() -> eframe::Result {
    let options = match rustlibrary_corpus_ui::theme::host_args(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    };
    let mut project = Application::interactive(options.extended, options.specimen, options.fixture);
    project.set_locale(options.locale);
    let mut catalogs = rustlibrary_corpus_ui::localization::CatalogFiles {
        directory: options.catalog_dir,
        format: options.catalog_format,
        ..Default::default()
    };
    if let Some(candidate) = catalogs.reload() {
        project.install_catalog(candidate);
    }
    eframe::run_native(
        "RustLibrary UI Corpus",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([640.0, 480.0]),
            ..Default::default()
        },
        Box::new(move |cc| {
            install_font_fallback(&cc.egui_ctx);
            Ok(Box::new(Host {
                project,
                catalogs,
                intents: IntentBatch::default(),
                worker: Worker::default(),
                theme: rustlibrary_corpus_ui::theme::ThemeSession::new(options.theme_path),
            }))
        }),
    )
}

fn install_font_fallback(ctx: &egui::Context) {
    let mut candidates = Vec::new();
    if let Some(root) = std::env::var_os("WINDIR") {
        let fonts = std::path::PathBuf::from(root).join("Fonts");
        candidates.extend(["YuGothR.ttc", "msgothic.ttc", "msyh.ttc"].map(|name| fonts.join(name)));
    }
    candidates.extend(
        [
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc",
        ]
        .map(std::path::PathBuf::from),
    );
    for path in candidates {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let Ok(font) = ab_glyph::FontRef::try_from_slice(&bytes) else {
            continue;
        };
        use ab_glyph::Font;
        if font.glyph_id('東').0 == 0 {
            continue;
        }
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "system-cjk".into(),
            egui::FontData::from_owned(bytes).into(),
        );
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts
                .families
                .entry(family)
                .or_default()
                .push("system-cjk".into());
        }
        ctx.set_fonts(fonts);
        break;
    }
}
