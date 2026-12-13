//! Generic egui adapter. No project command or state types.
use crate::model::{Control, Density, FormWidth, Intent, View};
use eframe::egui;

// Provisional presentation tokens; see docs/ui-style-guide.md. Keep these local
// to the adapter until the corpus earns a shared styling API.
#[derive(Clone, Copy)]
struct Metrics {
    gap: f32,
    page_padding: i8,
    dialog_padding: i8,
    body_size: f32,
    button_height: f32,
}
impl Metrics {
    fn new(density: Density) -> Self {
        match density {
            Density::Comfortable => Self {
                gap: 12.0,
                page_padding: 20,
                dialog_padding: 24,
                body_size: 16.0,
                button_height: 36.0,
            },
            Density::Compact => Self {
                gap: 8.0,
                page_padding: 12,
                dialog_padding: 16,
                body_size: 14.0,
                button_height: 32.0,
            },
        }
    }
    fn apply(self, ui: &mut egui::Ui) {
        // Reserve a gutter: floating scrollbars otherwise paint over fields.
        ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
        ui.spacing_mut().scroll.bar_width = 10.0;
        ui.spacing_mut().scroll.bar_inner_margin = 8.0;
        ui.spacing_mut().item_spacing = egui::vec2(12.0, self.gap);
        ui.spacing_mut().button_padding = egui::vec2(12.0, 8.0);
        ui.spacing_mut().interact_size.y = self.button_height;
        for (kind, size) in [
            (egui::TextStyle::Body, self.body_size),
            (egui::TextStyle::Button, 14.0),
            (egui::TextStyle::Heading, 24.0),
        ] {
            ui.style_mut()
                .text_styles
                .insert(kind, egui::FontId::proportional(size));
        }
    }
}

fn control(ui: &mut egui::Ui, control: &Control, intents: &mut Vec<Intent>) {
    ui.push_id(control.id(), |ui| match control {
        Control::Text { label, value, .. } => {
            let label_response = ui.label(label.as_str());
            let mut draft = value.clone();
            let response = ui.add(
                egui::TextEdit::singleline(&mut draft)
                    .id(egui::Id::new(("semantic-field", control.id())))
                    .desired_width(ui.available_width()),
            );
            response.clone().labelled_by(label_response.id);
            if response.changed() {
                intents.push(Intent::Edit(control.id(), draft));
            }
        }
        Control::Toggle { label, value, .. } => {
            let mut draft = *value;
            if ui.checkbox(&mut draft, label.as_str()).changed() {
                intents.push(Intent::Toggle(control.id(), draft));
            }
        }
        Control::List {
            id,
            label,
            items,
            selected,
        } => {
            ui.label(label.as_str());
            let mut rows = |ui: &mut egui::Ui| {
                for item in items {
                    ui.push_id(item.id, |ui| {
                        if ui
                            .selectable_label(*selected == Some(item.id), item.label.as_str())
                            .clicked()
                        {
                            intents.push(Intent::Select(id, item.id));
                        }
                    });
                }
                if items.is_empty() {
                    ui.label("No items available.");
                }
            };
            // Short choices belong in the form's natural flow. The outer form
            // already scrolls when the window is short; avoid nested scrolling
            // for ordinary small option sets, independent of font/row spacing.
            if items.len() <= 5 {
                rows(ui);
            } else {
                egui::ScrollArea::vertical()
                    .id_salt(("list", id))
                    .max_height(240.0)
                    .show(ui, rows);
            }
        }
        Control::Action { label, enabled, .. } => {
            if ui
                .add_enabled(
                    *enabled,
                    egui::Button::new(label.as_str())
                        .min_size(egui::vec2(96.0, ui.spacing().interact_size.y)),
                )
                .clicked()
            {
                intents.push(Intent::Activate(control.id()));
            }
        }
    });
}
fn controls(ui: &mut egui::Ui, items: &[Control], inline: bool, intents: &mut Vec<Intent>) {
    let mut index = 0;
    while index < items.len() {
        if inline && matches!(items[index], Control::Action { .. }) {
            ui.horizontal_wrapped(|ui| {
                while index < items.len() && matches!(items[index], Control::Action { .. }) {
                    control(ui, &items[index], intents);
                    index += 1;
                }
            });
        } else {
            control(ui, &items[index], intents);
            index += 1;
        }
    }
}
fn status(ui: &mut egui::Ui, view: &View) {
    ui.label(&view.message);
    if let Some(progress) = view.progress {
        ui.add(
            egui::ProgressBar::new(f32::from(progress) / 100.0)
                .show_percentage()
                .desired_width(ui.available_width()),
        );
    }
}

/// Conservative footer reservation based on the current font, labels and width.
/// If it would starve the body, use the whole-page fallback instead of clipping.
fn footer_height(ui: &egui::Ui, view: &View, actions: &[Control], metrics: Metrics) -> f32 {
    let width = ui.available_width();
    let mut rows = 0;
    let mut used = 0.0;
    for action in actions {
        let Control::Action { label, .. } = action else {
            continue;
        };
        let label_width = ui
            .painter()
            .layout_no_wrap(
                label.clone(),
                egui::TextStyle::Button.resolve(ui.style()),
                egui::Color32::WHITE,
            )
            .size()
            .x;
        let button_width = (label_width + ui.spacing().button_padding.x * 2.0).max(96.0);
        if rows == 0
            || !view.layout.inline_actions
            || used + ui.spacing().item_spacing.x + button_width > width
        {
            rows += 1;
            used = button_width;
        } else {
            used += ui.spacing().item_spacing.x + button_width;
        }
    }
    let message_height = ui
        .painter()
        .layout(
            view.message.clone(),
            egui::TextStyle::Body.resolve(ui.style()),
            egui::Color32::WHITE,
            width,
        )
        .size()
        .y;
    rows as f32 * (metrics.button_height + metrics.gap)
        + message_height
        + metrics.gap * 3.0
        + 4.0
        + if view.progress.is_some() {
            24.0 + metrics.gap
        } else {
            0.0
        }
}

pub fn render(ctx: &egui::Context, view: &View) -> Vec<Intent> {
    render_themed(ctx, view, &crate::theme::Theme::default())
}
pub fn render_themed(ctx: &egui::Context, view: &View, theme: &crate::theme::Theme) -> Vec<Intent> {
    let color = |value: &str| {
        let [r, g, b] = crate::theme::rgb(value).expect("validated theme color");
        egui::Color32::from_rgb(r, g, b)
    };
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = color(&theme.colors.background);
    visuals.window_fill = color(&theme.colors.surface);
    visuals.extreme_bg_color = color(&theme.colors.surface);
    visuals.override_text_color = Some(color(&theme.colors.text));
    visuals.widgets.noninteractive.fg_stroke.color = color(&theme.colors.muted);
    visuals.selection.bg_fill = color(&theme.colors.accent);
    visuals.selection.stroke.color = color(&theme.colors.text);
    visuals.widgets.active.bg_stroke.color = color(&theme.colors.focus);
    visuals.widgets.hovered.bg_stroke.color = color(&theme.colors.focus);
    visuals.error_fg_color = color(&theme.colors.error);
    ctx.set_visuals(visuals);
    let mut intents = Vec::new();
    let mut metrics = Metrics::new(view.layout.density);
    if let Some(padding) = theme.desktop.dialog.padding {
        metrics.dialog_padding = padding as i8;
    }
    if let Some(height) = theme.desktop.button.min_height {
        metrics.button_height = height;
    }
    egui::CentralPanel::default()
        .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(metrics.page_padding))
        .show(ctx, |ui| {
            metrics.apply(ui);
            // Constrain the viewport, not its contents, so the scrollbar gutter
            // is included in the preferred form width.
            let desired = match view.layout.width {
                FormWidth::Compact => 360.0,
                FormWidth::Reading => 560.0,
                FormWidth::Fill => ui.available_width(),
            };
            ui.set_max_width(desired.min(ui.available_width()));
            let split = view
                .controls
                .iter()
                .rposition(|c| !matches!(c, Control::Action { .. }))
                .map_or(0, |index| index + 1);
            let (body, actions) = view.controls.split_at(split);
            let footer = footer_height(ui, view, actions, metrics);
            let heading = 48.0 + metrics.gap;
            let docked = view.layout.dock_actions
                && !actions.is_empty()
                && ui.available_width() >= 240.0
                && ui.available_height() >= footer + heading + 96.0;
            if docked {
                ui.heading(&view.title);
                ui.separator();
                let body_height = (ui.available_height() - footer - metrics.gap).max(96.0);
                egui::ScrollArea::vertical()
                    .id_salt("form-scroll")
                    .max_width(desired.min(ui.available_width()))
                    .max_height(body_height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_enabled_ui(view.confirmation.is_none(), |ui| {
                            controls(ui, body, view.layout.inline_actions, &mut intents);
                        });
                    });
                ui.separator();
                ui.add_enabled_ui(view.confirmation.is_none(), |ui| {
                    controls(ui, actions, view.layout.inline_actions, &mut intents);
                });
                status(ui, view);
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("form-scroll")
                    .max_width(desired.min(ui.available_width()))
                    .show(ui, |ui| {
                        ui.heading(&view.title);
                        ui.separator();
                        ui.add_enabled_ui(view.confirmation.is_none(), |ui| {
                            controls(ui, &view.controls, view.layout.inline_actions, &mut intents);
                        });
                        ui.separator();
                        status(ui, view);
                    });
            }
        });
    if let Some(c) = &view.confirmation {
        let modal = egui::Modal::new(egui::Id::new("shared-confirmation"))
            .frame(egui::Frame::popup(&ctx.style()).inner_margin(metrics.dialog_padding))
            .show(ctx, |ui| {
                // A modal is a separate UI root: panel-local styles do not inherit.
                metrics.apply(ui);
                let width =
                    (ctx.screen_rect().width() - 2.0 * f32::from(metrics.dialog_padding) - 24.0)
                        .clamp(0.0, theme.desktop.dialog.content_width.unwrap_or(360.0));
                ui.set_width(width);
                ui.heading(&c.title);
                ui.label(&c.message);
                ui.add_space(metrics.gap);
                ui.horizontal_wrapped(|ui| {
                    for (label, accepted) in
                        [(c.accept.as_str(), true), (c.dismiss.as_str(), false)]
                    {
                        if ui
                            .add(
                                egui::Button::new(label)
                                    .min_size(egui::vec2(96.0, metrics.button_height)),
                            )
                            .clicked()
                        {
                            intents.push(Intent::Confirm(accepted));
                        }
                    }
                });
            });
        // Only an explicit choice or Escape dismisses the decision. Clicking the
        // backdrop must not silently cancel a workflow or activate the form.
        if modal.is_top_modal
            && !modal.any_popup_open
            && ctx.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
            && !intents
                .iter()
                .any(|intent| matches!(intent, Intent::Confirm(_)))
        {
            intents.push(Intent::Confirm(false));
        }
    }
    intents
}

/// Intercept native close until the shared policy approves. Returned intent must
/// be batched after field edits, including input received in the same frame.
pub fn window_close(ctx: &egui::Context, approved: bool) -> Option<Intent> {
    if approved {
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    } else if ctx.input(|input| input.viewport().close_requested()) {
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        return Some(Intent::RequestClose);
    }
    None
}

/// egui 0.31 counts passes, not frames. Subtract passes already completed in the
/// current Context::run to retain one identity across repeated layout passes.
pub fn frame_id(ctx: &egui::Context) -> u64 {
    ctx.cumulative_pass_nr() - ctx.output(|o| o.num_completed_passes as u64)
}

#[cfg(all(test, feature = "desktop-tests"))]
mod tests {
    use super::*;
    use crate::{model::IntentBatch, project::Project};
    use egui_kittest::{Harness, kittest::Queryable};
    #[test]
    fn resource_replacement_preserves_focused_text_identity() {
        let mut project = Project::new(true);
        project.set_locale(crate::localization::Locale::French);
        let mut harness = Harness::new_state(
            |ctx, state: &mut (Project, IntentBatch)| {
                for intent in state.1.begin(frame_id(ctx)) {
                    state.0.intent(intent);
                }
                for intent in render(ctx, &state.0.view()) {
                    state.1.push(intent);
                }
                ctx.request_repaint();
            },
            (project, IntentBatch::default()),
        );
        harness.get_by_label("Nom du projet").type_text("AB");
        harness.run_steps(3);
        harness.press_key(egui::Key::ArrowLeft);
        harness.run_steps(3);
        let fr =
            include_str!("../locales/fr.ftl").replace("Nom du projet", "Nom actualisé du projet");
        let (candidate, _) =
            crate::localization::validated_sources(include_str!("../locales/en.ftl"), &fr).unwrap();
        harness.state_mut().0.install_catalog(candidate);
        harness.run_steps(3);
        harness
            .input_mut()
            .events
            .push(egui::Event::Text("X".into()));
        harness.run_steps(3);
        assert_eq!(harness.state().0.draft.name, "AXB");
        assert!(harness.get_by_label("Nom actualisé du projet").is_focused());
        assert_eq!(harness.state().0.executions, 0);
    }

    #[test]
    fn locale_switch_keeps_focus_cursor_and_localized_confirmation() {
        let mut harness = Harness::new_state(
            |ctx, state: &mut (Project, IntentBatch)| {
                for intent in state.1.begin(frame_id(ctx)) {
                    state.0.intent(intent);
                }
                for intent in render(ctx, &state.0.view()) {
                    state.1.push(intent);
                }
                ctx.request_repaint();
            },
            (Project::new(true), IntentBatch::default()),
        );
        harness.get_by_label("Project name").type_text("AB");
        harness.run_steps(3);
        harness.press_key(egui::Key::ArrowLeft);
        harness.run_steps(3);
        harness
            .state_mut()
            .0
            .set_locale(crate::localization::Locale::French);
        harness.run_steps(3);
        harness
            .input_mut()
            .events
            .push(egui::Event::Text("X".into()));
        harness.run_steps(3);
        assert_eq!(harness.state().0.draft.name, "AXB");
        harness.get_by_label("Enregistrer").simulate_click();
        harness.run_steps(3);
        harness.get_by_label("Confirmer").click();
        harness.run_steps(3);
        assert_eq!(harness.state().0.executions, 1);
        harness
            .state_mut()
            .0
            .set_locale(crate::localization::Locale::Expanded);
        harness.run_steps(3);
        assert_eq!(harness.state().0.executions, 1);
        assert_eq!(harness.state().0.draft.name, "AXB");
    }

    #[test]
    fn docked_actions_stay_visible_and_resize_preserves_editing() {
        let mut harness = Harness::builder()
            .with_size(egui::vec2(640.0, 480.0))
            .build_state(
                |ctx, state: &mut (Project, IntentBatch)| {
                    for intent in state.1.begin(frame_id(ctx)) {
                        state.0.intent(intent);
                    }
                    for intent in render(ctx, &state.0.view()) {
                        state.1.push(intent);
                    }
                    ctx.request_repaint();
                },
                (Project::new(true), IntentBatch::default()),
            );
        harness.run_steps(3);
        let save = harness.get_by_label("Save").raw_bounds().unwrap();
        assert!(save.y0 > 300.0 && save.y1 < 480.0, "{save:?}");
        let title = harness
            .get_by_label("Project Configuration")
            .raw_bounds()
            .unwrap();
        assert!(title.y0 < 60.0);
        harness.get_by_label("Project name").type_text("AB");
        harness.run_steps(3);
        harness.press_key(egui::Key::ArrowLeft);
        harness.run_steps(3);
        // Force whole-page fallback, then return to docking without refocusing.
        harness.set_size(egui::vec2(240.0, 200.0));
        harness.run_steps(3);
        harness
            .input_mut()
            .events
            .push(egui::Event::Text("X".into()));
        harness.run_steps(3);
        harness.set_size(egui::vec2(640.0, 480.0));
        harness.run_steps(3);
        harness
            .input_mut()
            .events
            .push(egui::Event::Text("Y".into()));
        harness.run_steps(3);
        assert_eq!(harness.state().0.draft.name, "AXYB");
        harness.get_by_label("Save").simulate_click();
        harness.run_steps(3);
        assert!(harness.state().0.view().confirmation.is_some());
        assert_eq!(harness.state().0.executions, 0);
    }

    #[test]
    fn widget_input_validation_confirmation_and_extension() {
        let mut harness = Harness::new_state(
            |ctx, state: &mut (Project, IntentBatch)| {
                for intent in state.1.begin(frame_id(ctx)) {
                    state.0.intent(intent);
                }
                for intent in render(ctx, &state.0.view()) {
                    state.1.push(intent);
                }
                if ctx.output(|o| o.num_completed_passes) == 0 {
                    ctx.request_discard("exercise input across repeated passes");
                }
                ctx.request_repaint();
            },
            (Project::new(true), IntentBatch::default()),
        );
        harness.get_by_label("Save").click();
        harness.run_steps(3);
        assert!(harness.state().0.message.to_string().contains("required"));
        harness.get_by_label("Project name").type_text("Corpus");
        harness.run_steps(3);
        harness.get_by_label("Description").type_text("Extra field");
        harness.run_steps(3);
        harness.get_by_label("Enable backups").click();
        harness.run_steps(3);
        harness.get_by_label("Save").click();
        harness.run_steps(3);
        harness.get_by_label("Confirm").click();
        harness.run_steps(3);
        assert_eq!(harness.state().0.executions, 1);
        for _ in 0..10 {
            harness.state_mut().0.tick();
        }
        assert_eq!(
            harness.state().0.saved.as_ref().unwrap().description,
            "Extra field"
        );
        assert!(harness.state().0.saved.as_ref().unwrap().backups);
    }

    #[test]
    fn escape_dismisses_confirmation_without_losing_draft_or_saving() {
        let mut harness = Harness::new_state(
            |ctx, state: &mut (Project, IntentBatch)| {
                for intent in state.1.begin(frame_id(ctx)) {
                    state.0.intent(intent);
                }
                for intent in render(ctx, &state.0.view()) {
                    state.1.push(intent);
                }
                ctx.request_repaint();
            },
            (Project::default(), IntentBatch::default()),
        );
        harness.get_by_label("Project name").type_text("Preserved");
        harness.run_steps(3);
        harness.get_by_label("Save").click();
        harness.run_steps(3);
        assert!(harness.state().0.view().confirmation.is_some());
        harness.press_key(egui::Key::Escape);
        harness.run_steps(3);
        assert!(harness.state().0.view().confirmation.is_none());
        assert_eq!(harness.state().0.draft.name, "Preserved");
        assert_eq!(harness.state().0.executions, 0);
        assert!(harness.state().0.saved.is_none());
        // Escape also dismisses the shared close decision without approving exit.
        harness.get_by_label("Close").click();
        harness.run_steps(3);
        assert!(harness.state().0.view().confirmation.is_some());
        harness.press_key(egui::Key::Escape);
        harness.run_steps(3);
        assert!(!harness.state().0.should_close());
        assert!(harness.state().0.view().confirmation.is_none());
        // Reopening and explicitly confirming still executes exactly once.
        harness.get_by_label("Save").click();
        harness.run_steps(3);
        harness.get_by_label("Confirm").click();
        harness.run_steps(3);
        assert_eq!(harness.state().0.executions, 1);
    }

    #[test]
    fn theme_reload_preserves_focused_edit_and_rejects_bad_candidate() {
        let mut harness = Harness::new_state(
            |ctx, state: &mut (Project, IntentBatch, crate::theme::ThemeSession)| {
                for intent in state.1.begin(frame_id(ctx)) {
                    state.0.intent(intent);
                }
                for intent in render_themed(ctx, &state.0.view(), &state.2.active) {
                    state.1.push(intent);
                }
                ctx.request_repaint();
            },
            (
                Project::default(),
                IntentBatch::default(),
                crate::theme::ThemeSession::default(),
            ),
        );
        harness.get_by_label("Project name").type_text("AB");
        harness.run_steps(3);
        harness.press_key(egui::Key::ArrowLeft);
        harness.run_steps(3);
        assert!(
            harness
                .state_mut()
                .2
                .replace(include_str!("../themes/ocean.toml"))
        );
        harness.run_steps(3);
        harness
            .input_mut()
            .events
            .push(egui::Event::Text("X".into()));
        harness.run_steps(3);
        assert_eq!(harness.state().0.draft.name, "AXB");
        assert!(!harness.state_mut().2.replace("schema_version=5"));
        harness.run_steps(3);
        harness
            .input_mut()
            .events
            .push(egui::Event::Text("Y".into()));
        harness.run_steps(3);
        assert_eq!(harness.state().0.draft.name, "AXYB");
        assert_eq!(harness.state().0.executions, 0);
    }

    #[test]
    fn focused_text_survives_control_reorder_and_progress() {
        let mut harness = Harness::new_state(
            |ctx, state: &mut (Project, IntentBatch, bool)| {
                for intent in state.1.begin(frame_id(ctx)) {
                    state.0.intent(intent);
                }
                let mut view = state.0.view();
                if state.2 {
                    view.controls.reverse();
                }
                for intent in render(ctx, &view) {
                    state.1.push(intent);
                }
                ctx.request_repaint();
            },
            (Project::new(true), IntentBatch::default(), false),
        );
        harness.get_by_label("Project name").type_text("AB");
        harness.run_steps(3);
        harness.press_key(egui::Key::ArrowLeft);
        harness.run_steps(3);
        harness.state_mut().2 = true;
        harness.state_mut().0.layout = crate::model::LayoutHints {
            density: Density::Compact,
            width: FormWidth::Compact,
            inline_actions: false,
            dock_actions: false,
        };
        harness.run_steps(3);
        // Raw input, deliberately without refocusing the field after reorder.
        harness
            .input_mut()
            .events
            .push(egui::Event::Text("X".into()));
        harness.run_steps(3);
        assert_eq!(harness.state().0.draft.name, "AXB");
        let captured = harness.state().0.draft.clone();
        harness
            .state_mut()
            .0
            .command(crate::project::Command::Save(captured))
            .unwrap();
        harness.state_mut().0.tick();
        harness
            .input_mut()
            .events
            .push(egui::Event::Text("Y".into()));
        harness.run_steps(3);
        for _ in 0..10 {
            harness.state_mut().0.tick();
        }
        assert_eq!(harness.state().0.draft.name, "AXYB");
        assert_eq!(harness.state().0.saved.as_ref().unwrap().name, "AXB");
    }

    #[test]
    fn list_clicks_keep_identity_across_item_reordering() {
        let mut harness = Harness::new_state(
            |ctx, state: &mut (Project, IntentBatch, bool)| {
                for intent in state.1.begin(frame_id(ctx)) {
                    state.0.intent(intent);
                }
                let mut view = state.0.view();
                if state.2 {
                    for control in &mut view.controls {
                        if let Control::List { items, .. } = control {
                            items.reverse();
                        }
                    }
                }
                for intent in render(ctx, &view) {
                    state.1.push(intent);
                }
                ctx.request_repaint();
            },
            (Project::new(true), IntentBatch::default(), false),
        );
        harness.get_by_label("Release").click();
        harness.run_steps(3);
        assert_eq!(
            harness.state().0.draft.profile,
            crate::project::BuildProfile::Release
        );
        harness.state_mut().2 = true;
        harness.run_steps(3);
        assert_eq!(
            harness.state().0.draft.profile,
            crate::project::BuildProfile::Release
        );
        harness.get_by_label("Test").click();
        harness.run_steps(3);
        assert_eq!(
            harness.state().0.draft.profile,
            crate::project::BuildProfile::Test
        );
    }

    #[test]
    fn native_close_is_deferred_until_shared_policy_approves() {
        let ctx = egui::Context::default();
        let mut input = egui::RawInput::default();
        input
            .viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .events
            .push(egui::ViewportEvent::Close);
        let mut batch = IntentBatch::default();
        batch.begin(0);
        let output = ctx.run(input, |ctx| {
            if let Some(intent) = window_close(ctx, false) {
                batch.push(intent);
            }
            // Even if a close event was collected first, final field edits must
            // reach the model before deciding whether the session is clean.
            batch.push(Intent::Edit("name", "Same-frame draft".into()));
        });
        assert!(
            output.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .any(|c| matches!(c, egui::ViewportCommand::CancelClose))
        );
        let mut p = Project::default();
        for intent in batch.begin(1) {
            p.intent(intent);
        }
        assert!(!p.should_close());
        assert!(p.view().confirmation.is_some());
        p.intent(Intent::Confirm(true));
        let output = ctx.run(Default::default(), |ctx| {
            assert!(window_close(ctx, p.should_close()).is_none());
        });
        assert!(
            output.viewport_output[&egui::ViewportId::ROOT]
                .commands
                .iter()
                .any(|c| matches!(c, egui::ViewportCommand::Close))
        );
    }

    #[test]
    fn multiple_egui_passes_have_one_frame_identity() {
        let ctx = egui::Context::default();
        let mut batch = IntentBatch::default();
        let mut delivered = Vec::new();
        let output = ctx.run(Default::default(), |ctx| {
            delivered.extend(batch.begin(frame_id(ctx)));
            batch.push(Intent::Activate("counter"));
            if ctx.output(|o| o.num_completed_passes) == 0 {
                ctx.request_discard("corpus repeated layout");
            }
        });
        assert!(output.platform_output.num_completed_passes > 1);
        assert!(delivered.is_empty());
        let _ = ctx.run(Default::default(), |ctx| {
            delivered.extend(batch.begin(frame_id(ctx)));
        });
        assert_eq!(delivered, vec![Intent::Activate("counter")]);
    }
}
