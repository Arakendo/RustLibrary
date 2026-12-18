pub use rustlibrary_ui_egui::*;

#[cfg(all(test, feature = "desktop-tests"))]
mod tests {
    use super::*;
    use crate::model::{Control, Density, FormWidth, Intent};
    use crate::{model::IntentBatch, project::Project};
    use eframe::egui;
    use egui_kittest::{Harness, kittest::Queryable};
    #[test]
    fn inspector_scrollbar_tracks_the_padded_window_edge() {
        let ctx = egui::Context::default();
        let view = crate::inspector::Inspector::default().view();
        for width in [740.0, 1340.0, 900.0] {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 480.0));
            let mut output = egui::FullOutput::default();
            for _ in 0..4 {
                output = ctx.run(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    },
                    |ctx| {
                        render(ctx, &view);
                    },
                );
            }
            let edge = width - 20.0;
            assert!(
                output.shapes.iter().any(|shape| {
                    matches!(&shape.shape, egui::Shape::Rect(r) if r.rect.height()>150.0
                    && (r.rect.width()-10.0).abs()<1.0 && (r.rect.right()-edge).abs()<2.0)
                }),
                "missing scrollbar at {edge}"
            );
        }
    }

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
