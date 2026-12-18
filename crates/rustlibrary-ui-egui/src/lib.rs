#![doc = include_str!("../README.md")]
//! Generic egui adapter. No project command or state types.
use rustlibrary_ui::model::{Choice, Id, visible};
use rustlibrary_ui::model::{Control, Density, FormWidth, Intent, View};

fn choice_row(
    ui: &mut egui::Ui,
    group: &Choice,
    primary: bool,
    out: &mut Vec<Intent>,
) -> Vec<egui::Id> {
    let mut targets = vec![];
    ui.push_id(group.id, |ui| {
        let font = egui::TextStyle::Button.resolve(ui.style());
        let width = group
            .options
            .iter()
            .map(|o| {
                ui.painter()
                    .layout_no_wrap(visible(&o.label), font.clone(), egui::Color32::WHITE)
                    .size()
                    .x
                    + 2.0 * ui.spacing().button_padding.x
                    + ui.spacing().item_spacing.x
            })
            .sum::<f32>();
        let inline = width + 120.0 <= ui.available_width();
        let mut selected_id = None;
        let mut picked = false;
        let mut options = |ui: &mut egui::Ui| {
            for o in &group.options {
                ui.push_id(o.key, |ui| {
                    let r = ui.add_enabled(
                        o.disabled.is_none(),
                        egui::SelectableLabel::new(o.key == group.selected, visible(&o.label)),
                    );
                    if let Some(reason) = &o.disabled {
                        r.on_disabled_hover_text(visible(reason));
                    } else {
                        targets.push(r.id);
                        if o.key == group.selected {
                            selected_id = Some(r.id);
                        }
                        if r.gained_focus() && (!inline || !primary) {
                            r.scroll_to_me(None);
                        }
                        if r.clicked() {
                            picked = true;
                            r.request_focus();
                            if let Ok(intent) = group.choose(o.key, primary) {
                                out.push(intent)
                            }
                        }
                    }
                });
            }
        };
        if inline {
            ui.horizontal(|ui| {
                ui.label(&group.label);
                options(ui);
            });
        } else {
            let selected = group
                .options
                .iter()
                .find(|o| o.key == group.selected)
                .map(|o| visible(&o.label))
                .unwrap_or_default();
            let response = egui::ComboBox::new(group.id, &group.label)
                .selected_text(selected)
                .height(210.0)
                .show_ui(ui, options);
            let button = response.response;
            if picked {
                ui.memory_mut(|m| m.close_popup());
            }
            if response.inner.is_some() && !egui::ComboBox::is_open(ui.ctx(), button.id) {
                button.request_focus();
            } else if button.clicked() {
                if let Some(id) = selected_id.or_else(|| targets.first().copied()) {
                    ui.memory_mut(|m| m.request_focus(id));
                }
            }
            targets.insert(0, button.id);
        }
        // Preserve keyboard ownership when the same group switches presentation.
        let layout_key = ui.id().with("choice-layout");
        let focused = ui.memory(|m| m.focused());
        let (was_inline, owned_focus, picker) = ui.data_mut(|d| {
            let previous = d.get_temp::<(bool, bool, Option<egui::Id>)>(layout_key);
            let owns_focus = focused.is_some_and(|id| targets.contains(&id));
            let button = if inline {
                None
            } else {
                targets.first().copied()
            };
            d.insert_temp(layout_key, (inline, owns_focus, button));
            previous.unwrap_or((inline, false, None))
        });
        if inline && picker.is_some_and(|id| egui::ComboBox::is_open(ui.ctx(), id)) {
            ui.memory_mut(|m| m.close_popup());
        }
        let resized = was_inline != inline && owned_focus;
        let first = targets.first().copied();
        let last = targets.last().copied();
        let target = if resized {
            selected_id.or(first)
        } else if focused.is_some_and(|id| targets.contains(&id)) {
            let offset = usize::from(!inline);
            if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Home)) {
                targets.get(offset).copied()
            } else if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::End)) {
                last
            } else {
                None
            }
        } else {
            None
        };
        if let Some(id) = target {
            ui.memory_mut(|m| m.request_focus(id));
        }
    });
    targets
}

/// On overflow egui makes both the drag surface and scrollbar focusable.
/// Skip their pointer interaction only during keyboard traversal. Programmatic
/// scrolling still works, so a focused control can reveal itself in the pane.
fn inspection_scroll(ui: &egui::Ui) -> egui::ScrollArea {
    use egui::Key::*;
    let traversing = ui.input(|i| {
        [ArrowUp, ArrowDown, ArrowLeft, ArrowRight, Tab]
            .into_iter()
            .any(|key| i.key_pressed(key))
    });
    egui::ScrollArea::vertical().enable_scrolling(!traversing)
}

fn review(ui: &mut egui::Ui, preview: &rustlibrary_ui::model::Preview, out: &mut Vec<Intent>) {
    let key = egui::Id::new(("review", preview.key.serial));
    let escape = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
    ui.heading(visible(&preview.title));
    ui.separator();
    let height = (ui.available_height() - 82.0).max(48.0);
    let body = inspection_scroll(ui)
        .id_salt(key)
        .max_height(height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for line in preview.lines() {
                ui.add(egui::Label::new(line).wrap().selectable(false));
            }
            let content = ui.min_rect();
            for (key, align) in [
                (egui::Key::Home, egui::Align::Min),
                (egui::Key::End, egui::Align::Max),
            ] {
                if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key)) {
                    ui.scroll_to_rect(content, Some(align));
                }
            }
            for (k, delta) in [
                (egui::Key::PageDown, -height * 0.8),
                (egui::Key::PageUp, height * 0.8),
                (egui::Key::ArrowDown, -32.),
                (egui::Key::ArrowUp, 32.),
            ] {
                if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, k)) {
                    ui.scroll_with_delta(egui::vec2(0., delta));
                }
            }
        });
    ui.separator();
    ui.horizontal_wrapped(|ui| {
        let cancel = ui.button(&preview.cancel);
        let reached_end =
            body.state.offset.y + body.inner_rect.height() + 1.0 >= body.content_size.y;
        let accept = ui.add_enabled(reached_end, egui::Button::new(&preview.accept));
        if !reached_end {
            ui.label("Scroll to the end to confirm");
        }
        let first = ui.data_mut(|d| {
            let marker = egui::Id::new("active-review");
            let first = d.get_temp::<egui::Id>(marker) != Some(key);
            d.insert_temp(marker, key);
            first
        });
        if first || (!reached_end && ui.memory(|m| m.had_focus_last_frame(accept.id))) {
            cancel.request_focus();
        }
        if escape || cancel.clicked() {
            out.push(Intent::Decide(preview.key.clone(), false));
        } else if accept.clicked() {
            out.push(Intent::Decide(preview.key.clone(), true));
        }
    });
}

// One hit target per row, independent of the number of wrapped lines.
fn result_line(
    ui: &mut egui::Ui,
    table: &rustlibrary_ui::results::Table,
    row: Option<&rustlibrary_ui::results::Row>,
    compact: bool,
    stripe: bool,
) -> egui::Response {
    use egui::{Color32, TextStyle, vec2};
    let width = ui.available_width();
    let gap = ui.spacing().item_spacing.x;
    let inset = 26.;
    let inner = (width - inset - gap).max(1.);
    let count = table.columns.len().max(1);
    let span = if compact {
        inner
    } else {
        (inner + gap) / count as f32 - gap
    };
    let selected = row.is_some_and(|r| table.selected.as_ref() == Some(&r.key));
    let disabled = row.and_then(|r| r.disabled.as_deref());
    let mut lines = Vec::new();
    let mut height = 0_f32;
    let mut add = |text: String, x: f32, y: f32, w: f32, style: TextStyle| {
        let galley = ui.painter().layout(
            text,
            style.resolve(ui.style()),
            Color32::PLACEHOLDER,
            w.max(1.),
        );
        let bottom = y + galley.size().y;
        lines.push((vec2(inset + x, y), galley));
        bottom
    };
    for (i, title) in table.columns.iter().enumerate() {
        let text = match row {
            None => visible(title),
            Some(r) if i == 0 => visible(&r.key),
            Some(r) if compact => format!("{}: {}", visible(title), visible(&r.cells[i])),
            Some(r) => visible(&r.cells[i]),
        };
        let (x, y) = if compact {
            (0., height)
        } else {
            (i as f32 * (span + gap), 0.)
        };
        let font = if i == 0 && row.is_some() {
            TextStyle::Button
        } else {
            TextStyle::Body
        };
        height = height.max(add(text, x, y, span, font));
    }
    if let Some(reason) = disabled {
        height = add(
            format!("Disabled · {}", visible(reason)),
            0.,
            height + 3.,
            inner,
            TextStyle::Small,
        );
    }
    let h = (height + 12.).max(ui.spacing().interact_size.y);
    let (auto, rect) = ui.allocate_space(vec2(width, h));
    let id = row.map_or(auto, |r| {
        ui.make_persistent_id((
            "row",
            table.id,
            table.request.serial,
            &table.request.context,
            &r.key,
        ))
    });
    let enabled = disabled.is_none() && !table.busy && table.error.is_none();
    let response = ui.interact(
        rect,
        id,
        if row.is_some() && enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    if let Some(r) = row {
        response.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::SelectableLabel,
                enabled,
                selected,
                visible(&r.key),
            )
        });
    }
    let description = lines
        .iter()
        .skip(usize::from(row.is_some()))
        .map(|(_, galley)| galley.text())
        .collect::<Vec<_>>()
        .join(" · ");
    ui.ctx().accesskit_node_builder(id, |node| {
        if row.is_some() {
            node.set_description(description);
            node.set_selected(selected);
            if !enabled {
                node.set_disabled();
            }
        } else {
            node.set_role(egui::accesskit::Role::Label);
            node.set_value(description);
        }
    });
    if ui.is_rect_visible(rect) {
        let visuals = ui.style().interact_selectable(&response, selected);
        if selected || response.hovered() || response.has_focus() {
            ui.painter().rect(
                rect,
                visuals.corner_radius,
                visuals.weak_bg_fill,
                visuals.bg_stroke,
                egui::StrokeKind::Inside,
            );
        } else if stripe {
            ui.painter()
                .rect_filled(rect, 2., ui.visuals().faint_bg_color);
        }
        let color = if disabled.is_some() {
            ui.visuals().weak_text_color()
        } else {
            visuals.text_color()
        };
        if selected {
            ui.painter().text(
                rect.left_center() + vec2(12., 0.),
                egui::Align2::CENTER_CENTER,
                "✓",
                TextStyle::Button.resolve(ui.style()),
                color,
            );
        }
        for (pos, galley) in lines {
            let top = if compact || disabled.is_some() {
                6.
            } else {
                (h - galley.size().y) / 2.
            };
            ui.painter()
                .galley(rect.min + pos + vec2(0., top), galley, color);
        }
    }
    response
}

#[derive(Clone, PartialEq)]
struct RowClick {
    request: rustlibrary_ui::results::Request,
    key: String,
    frame: u64,
    time: f64,
    activated: bool,
}

fn row_action(
    ui: &egui::Ui,
    r: &egui::Response,
    table: &rustlibrary_ui::results::Table,
    key: &str,
    click_id: egui::Id,
) -> rustlibrary_ui::results::Action {
    use rustlibrary_ui::results::Action;
    let selected = table.selected.as_deref() == Some(key);
    let pointer = r.clicked_by(egui::PointerButton::Primary);
    let activate = if pointer {
        let frame = frame_id(ui.ctx());
        // egui counts clicks across widgets. A section click followed by two
        // row clicks can be a global triple-click. Count the row pair locally.
        let time = ui.input(|i| i.time);
        let delay = ui.ctx().options(|o| o.input_options.max_double_click_delay);
        ui.data_mut(|data| {
            let previous = data
                .get_temp::<RowClick>(click_id)
                .filter(|c| c.request == table.request && c.key == key);
            if let Some(click) = &previous {
                if click.frame == frame {
                    return click.activated;
                }
            }
            let activated = previous.is_some_and(|c| !c.activated && time - c.time < delay);
            data.insert_temp(
                click_id,
                RowClick {
                    request: table.request.clone(),
                    key: key.into(),
                    frame,
                    time,
                    activated,
                },
            );
            activated
        })
    } else {
        ui.input(|i| {
            i.events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::Key {
                        key: egui::Key::Enter,
                        pressed: true,
                        repeat: false,
                        ..
                    }
                )
            })
        })
    };
    if selected && activate {
        Action::Activate(key.into())
    } else {
        Action::Select(key.into())
    }
}

fn long_token(text: &str) -> bool {
    text.chars().count() >= 32 && !text.contains(char::is_whitespace)
}

fn detail_value(ui: &mut egui::Ui, value: String, emphasis: bool) {
    if !long_token(&value) {
        ui.label(value);
        return;
    }
    // Balance long ASCII identifiers across lines without inserting breaks
    // into the underlying text. Let egui shape non-ASCII clusters itself.
    let width = ui.available_width();
    let mut wrap = width;
    if value.is_ascii() {
        let font = egui::TextStyle::Monospace.resolve(ui.style());
        let advance = ui.fonts(|f| f.glyph_width(&font, '0'));
        let capacity = ((width / advance).floor() as usize).max(1);
        let lines = value.len().div_ceil(capacity);
        wrap = width.min((value.len().div_ceil(lines) as f32 + 0.5) * advance);
    }
    ui.scope(|ui| {
        ui.set_max_width(wrap);
        let text = egui::RichText::new(value).monospace();
        ui.label(if emphasis { text.strong() } else { text });
    });
}

fn detail_body(
    ui: &mut egui::Ui,
    t: &rustlibrary_ui::results::Table,
    detail: &rustlibrary_ui::results::Detail,
    out: &mut Vec<Intent>,
    targets: &mut Vec<egui::Id>,
) {
    use rustlibrary_ui::results::Action;
    ui.heading(visible(&detail.key));
    if let Some(row) = t.openable() {
        ui.label(visible(&row.cells.join(" / ")));
    }
    for status in &detail.statuses {
        let separate = long_token(&status.text);
        let label = if separate {
            format!("{} · {}", visible(&status.scope), visible(&status.revision))
        } else {
            status.display()
        };
        let text = egui::RichText::new(label);
        ui.label(if status.emphasis { text.strong() } else { text });
        if separate {
            detail_value(ui, visible(&status.text), status.emphasis);
        }
    }
    ui.separator();
    for c in &detail.comparisons {
        ui.strong(format!(
            "{} · {}",
            visible(&c.field),
            visible(&c.assessment)
        ));
        let pair = [&c.left, &c.right];
        let value = |ui: &mut egui::Ui, index: usize| {
            let (label, text) = pair[index];
            ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                ui.label(egui::RichText::new(visible(label)).weak());
                detail_value(ui, text.display(), false);
            });
        };
        if ui.available_width() >= 400. {
            ui.columns(2, |cols| {
                value(&mut cols[0], 0);
                value(&mut cols[1], 1);
            });
        } else {
            value(ui, 0);
            value(ui, 1);
        }
        ui.separator();
    }
    if !detail.related.is_empty() {
        ui.strong("Related");
        for key in &detail.related {
            let row = t.page.rows.iter().find(|r| &r.key == key);
            let reason = match row {
                Some(r) => r.disabled.as_deref(),
                None => Some("Unavailable"),
            };
            let label = format!(
                "{} · {}",
                visible(key),
                row.and_then(|r| r.cells.get(1))
                    .map_or_else(String::new, |s| visible(s))
            );
            ui.push_id((&detail.key, key), |ui| {
                let link = ui.add_enabled(reason.is_none(), egui::Button::new(label));
                if let Some(reason) = reason {
                    ui.label(visible(reason));
                } else {
                    targets.push(link.id);
                    if link.gained_focus() {
                        link.scroll_to_me(None);
                    }
                    if link.clicked() {
                        out.push(t.intent(Action::Follow {
                            from: detail.key.clone(),
                            to: key.clone(),
                        }));
                    }
                }
            });
        }
    }
}

fn detail_pane(
    ui: &mut egui::Ui,
    t: &rustlibrary_ui::results::Table,
    detail: &rustlibrary_ui::results::Detail,
    first: bool,
    out: &mut Vec<Intent>,
    targets: &mut Vec<egui::Id>,
) {
    use rustlibrary_ui::results::Action;
    // Columns justify their children by default, including wrapped glyphs.
    ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
        ui.style_mut().interaction.selectable_labels = false;
        let height = ui
            .available_height()
            .min(ui.clip_rect().bottom() - ui.cursor().top());
        ui.set_height(height.max(0.));
        egui::Frame::group(ui.style())
            .inner_margin(12)
            .show(ui, |ui| {
                let area = ui.available_rect_before_wrap();
                ui.set_min_size(area.size());
                let gap = ui.spacing().item_spacing.y;
                let button_height = ui.spacing().interact_size.y.max(
                    ui.text_style_height(&egui::TextStyle::Button)
                        + 2. * ui.spacing().button_padding.y,
                );
                // Register Back before the links so Tab enters the record.
                let mut footer = area;
                footer.min.y = (area.bottom() - button_height).max(area.top());
                let mut bar = ui.new_child(
                    egui::UiBuilder::new()
                        .id_salt("detail-footer")
                        .max_rect(footer),
                );
                let start = targets.len();
                let back = bar.button("Back");
                targets.push(back.id);
                if first {
                    back.request_focus();
                }
                if back.clicked()
                    || ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
                {
                    out.push(t.intent(Action::Back(detail.key.clone())));
                }
                ui.painter().hline(
                    area.x_range(),
                    footer.top() - gap,
                    ui.visuals().widgets.noninteractive.bg_stroke,
                );
                let body_height = (footer.top() - area.top() - 2. * gap).max(0.);
                inspection_scroll(ui)
                    .id_salt(("detail", t.id, t.request.serial, &detail.key))
                    .max_height(body_height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        detail_body(ui, t, detail, out, targets);
                        for (key, delta) in [(egui::Key::PageDown, -1.), (egui::Key::PageUp, 1.)] {
                            if ui.memory(|m| {
                                m.focused().is_some_and(|id| targets[start..].contains(&id))
                            }) && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key))
                            {
                                ui.scroll_with_delta(egui::vec2(
                                    0.,
                                    delta * ui.clip_rect().height() * 0.8,
                                ));
                            }
                        }
                    });
            });
    });
}

fn results_table(
    ui: &mut egui::Ui,
    t: &rustlibrary_ui::results::Table,
    message: &str,
    out: &mut Vec<Intent>,
    targets: &mut Vec<egui::Id>,
) {
    let marker = ui.id().with(("opened", t.id));
    let old = ui.data(|d| d.get_temp::<(u64, String, bool)>(marker));
    if let Some(detail) = t.current_detail() {
        let wide = ui.available_width() >= 960.;
        let identity = (t.request.serial, detail.key.clone(), wide);
        let first = old.as_ref() != Some(&identity);
        ui.data_mut(|d| d.insert_temp(marker, identity));
        if wide {
            ui.columns(2, |cols| {
                results_list(&mut cols[0], t, "", out, targets, false);
                detail_pane(&mut cols[1], t, detail, first, out, targets);
            });
        } else {
            detail_pane(ui, t, detail, first, out, targets);
        }
    } else {
        ui.data_mut(|d| d.remove::<(u64, String, bool)>(marker));
        let returning = old.is_some_and(|(serial, key, _)| {
            serial == t.request.serial && t.selected.as_ref() == Some(&key)
        });
        results_list(ui, t, message, out, targets, returning);
    }
}

fn results_list(
    ui: &mut egui::Ui,
    t: &rustlibrary_ui::results::Table,
    message: &str,
    out: &mut Vec<Intent>,
    targets: &mut Vec<egui::Id>,
    returning: bool,
) {
    use rustlibrary_ui::results::Action;
    ui.push_id(t.id, |ui| {
        ui.horizontal_wrapped(|ui| {
            for source in &t.sources {
                let r = ui.selectable_label(*source == t.request.context, visible(source));
                targets.push(r.id);
                if r.clicked() {
                    out.push(t.intent(Action::Source(source.clone())));
                }
            }
            ui.separator();
            ui.label("Filter");
            for q in &t.filters {
                let filter = ui.selectable_label(*q == t.request.query, visible(q));
                targets.push(filter.id);
                if filter.clicked() {
                    out.push(t.intent(Action::Filter(q.clone())));
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            let sort = ui.button(if t.request.descending {
                "Key descending"
            } else {
                "Key ascending"
            });
            targets.push(sort.id);
            if sort.clicked() {
                out.push(t.intent(Action::Reverse));
            }
            for (name, enabled, action) in [
                ("Previous", t.request.cursor > 0, Action::Previous),
                ("Next", t.page.next.is_some(), Action::Next),
            ] {
                let button = ui.add_enabled(enabled, egui::Button::new(name));
                if enabled {
                    targets.push(button.id);
                }
                if button.clicked() {
                    out.push(t.intent(action));
                }
            }
            ui.label(t.summary());
        });
        // Keep the toolbar and action outside the row viewport. The surrounding
        // inspection scroll area remains available for very short windows.
        let gap = ui.spacing().item_spacing.y;
        let button_height = ui.spacing().interact_size.y.max(44.0);
        let pane_height = (ui.clip_rect().bottom().min(ui.max_rect().bottom())
            - ui.cursor().top()
            - button_height
            - gap
            - 22.0)
            .max(92.0);
        let row_start = targets.len();
        let paging = ui.id().with("keyboard-page");
        let pending = ui.data(|d| d.get_temp::<rustlibrary_ui::results::Request>(paging));
        let focus_key = ui.id().with("result-focus");
        let previous = ui.data(|d| d.get_temp::<(u64, String, bool)>(focus_key));
        let mut current = None;
        egui::Frame::group(ui.style())
            .inner_margin(8)
            .show(ui, |ui| {
                inspection_scroll(ui)
                    .id_salt(("result-page", t.request.serial))
                    .max_height(pane_height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let compact =
                            ui.available_width() < (t.columns.len() as f32 * 120.).max(450.);
                        let click_id = ui.id().with(("last-row-click", t.id));
                        let mut row_clicked = false;
                        ui.spacing_mut().item_spacing.y = 3.;
                        if !compact {
                            result_line(ui, t, None, false, false);
                        }
                        for (i, row) in t.page.rows.iter().enumerate() {
                            let r = result_line(ui, t, Some(row), compact, i % 2 == 0);
                            if row.disabled.is_some() || t.busy || t.error.is_some() {
                                continue;
                            }
                            targets.push(r.id);
                            let same_row = previous.as_ref().filter(|(serial, key, _)| {
                                *serial == t.request.serial && key == &row.key
                            });
                            if (returning && t.selected.as_ref() == Some(&row.key))
                                || same_row.is_some_and(|(_, _, old)| *old != compact)
                            {
                                r.request_focus();
                            }
                            if r.has_focus() {
                                if same_row.is_none_or(|(_, _, old)| *old != compact) {
                                    r.scroll_to_me(None);
                                }
                                current = Some((t.request.serial, row.key.clone(), compact));
                            }
                            if r.clicked() {
                                r.request_focus();
                                row_clicked = r.clicked_by(egui::PointerButton::Primary);
                                out.push(t.intent(row_action(ui, &r, t, &row.key, click_id)));
                            }
                        }
                        if !row_clicked && ui.input(|i| i.pointer.any_click()) {
                            ui.data_mut(|d| d.remove::<RowClick>(click_id));
                        }
                    });
            });
        ui.data_mut(|d| {
            if let Some(focus) = current {
                d.insert_temp(focus_key, focus);
            } else {
                d.remove::<(u64, String, bool)>(focus_key);
            }
        });
        let rows = &targets[row_start..];
        let focused = ui.memory(|m| m.focused());
        let pressed = |key| ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
        if let Some(expected) = pending.filter(|req| req.serial <= t.request.serial && !t.busy) {
            ui.data_mut(|d| d.remove::<rustlibrary_ui::results::Request>(paging));
            // A sort, filter or source change must not inherit a pending page jump.
            if expected == t.request {
                if let Some(id) = rows.first() {
                    ui.memory_mut(|m| m.request_focus(*id));
                }
            }
        } else if focused.is_some_and(|id| rows.contains(&id)) && !t.busy {
            let jump = if pressed(egui::Key::PageDown) {
                t.page.next.map(|cursor| (Action::Next, cursor))
            } else if pressed(egui::Key::PageUp) {
                t.request
                    .cursor
                    .checked_sub(t.limit)
                    .map(|cursor| (Action::Previous, cursor))
            } else {
                None
            };
            if let Some((action, cursor)) = jump {
                let mut expected = t.request.clone();
                expected.serial += 1;
                expected.cursor = cursor;
                ui.data_mut(|d| d.insert_temp(paging, expected));
                out.push(t.intent(action));
            } else if pressed(egui::Key::Home) {
                ui.memory_mut(|m| m.request_focus(rows[0]));
            } else if pressed(egui::Key::End) {
                ui.memory_mut(|m| m.request_focus(rows[rows.len() - 1]));
            }
        }
        let selected = t.openable().map(|row| &row.key);
        let label = selected.map_or_else(
            || "Open".to_owned(),
            |key| {
                let text = format!("Open {}", visible(key));
                let size = ui
                    .painter()
                    .layout_no_wrap(
                        text.clone(),
                        egui::TextStyle::Button.resolve(ui.style()),
                        egui::Color32::WHITE,
                    )
                    .size();
                if size.x + 2. * ui.spacing().button_padding.x > ui.available_width() * 0.6 {
                    "Open".to_owned()
                } else {
                    text
                }
            },
        );
        ui.horizontal_wrapped(|ui| {
            let response = ui.add_enabled(
                selected.is_some() && !t.busy,
                egui::Button::new(label).min_size(egui::vec2(120.0, ui.spacing().interact_size.y)),
            );
            if let Some(key) = selected {
                targets.push(response.id);
                let response = response.on_hover_text(visible(key));
                if response.clicked() {
                    out.push(t.intent(Action::Activate(key.clone())));
                }
            }
            if !message.is_empty() {
                ui.label(egui::RichText::new(visible(message)).monospace());
            }
        });
    });
}

fn property_rows(
    ui: &mut egui::Ui,
    fields: &[rustlibrary_ui::model::Property],
    intents: &mut Vec<Intent>,
    targets: &mut Vec<egui::Id>,
) {
    let width = ui.available_width();
    let gap = ui.spacing().item_spacing.x;
    let label_width = (width * 0.18).clamp(100.0, 160.0);
    let action_width = if fields.iter().any(|p| p.copy || p.inspect) {
        204.0
    } else {
        0.0
    };
    let stacked = width < 480.0;
    let inline = width >= label_width + action_width + 2.0 * gap + 450.0;
    ui.separator();
    for field in fields {
        ui.push_id(field.id, |ui| {
            let name = |ui: &mut egui::Ui| {
                ui.add(
                    egui::Label::new(egui::RichText::new(visible(&field.label)).strong())
                        .wrap()
                        .selectable(false),
                );
            };
            let value = |ui: &mut egui::Ui| {
                let response = ui.add(
                    egui::Label::new(egui::RichText::new(field.display()).monospace())
                        .wrap()
                        .selectable(field.copy),
                );
                if !field.copy {
                    response.on_hover_text("Copy disabled");
                }
            };
            let mut actions = |ui: &mut egui::Ui| {
                for (allowed, label, intent) in [
                    (field.inspect, "Inspect exact", Intent::Inspect(field.id)),
                    (field.copy, "Copy", Intent::CopyValue(field.id)),
                ] {
                    if allowed {
                        let button = ui.button(label);
                        if button.gained_focus() && !ui.clip_rect().contains_rect(button.rect) {
                            button.scroll_to_me(Some(egui::Align::Center));
                        }
                        targets.push(button.id);
                        if button.clicked() {
                            intents.push(intent);
                        }
                    }
                }
            };
            let column = egui::Layout::top_down(egui::Align::Min);
            if stacked {
                name(ui);
                value(ui);
            } else {
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(egui::vec2(label_width, 0.0), column, |ui| {
                        ui.set_width(label_width);
                        name(ui);
                    });
                    let remaining =
                        ui.available_width() - if inline { action_width + gap } else { 0.0 };
                    ui.allocate_ui_with_layout(egui::vec2(remaining, 0.0), column, |ui| {
                        ui.set_width(remaining);
                        value(ui);
                    });
                    if inline && (field.inspect || field.copy) {
                        ui.horizontal(&mut actions);
                    }
                });
            }
            if !inline && (field.inspect || field.copy) {
                ui.horizontal_wrapped(|ui| {
                    if !stacked {
                        ui.add_space(label_width + gap);
                    }
                    actions(ui);
                });
            }
        });
    }
}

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
    render_themed(ctx, view, &rustlibrary_ui::theme::Theme::default())
}
pub fn render_themed(
    ctx: &egui::Context,
    view: &View,
    theme: &rustlibrary_ui::theme::Theme,
) -> Vec<Intent> {
    let color = |value: &str| {
        let [r, g, b] = rustlibrary_ui::theme::rgb(value).expect("validated theme color");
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
            if let Some(page) = &view.inspection {
                let return_key = egui::Id::new("inspection-return");
                if let Some(preview) = &page.preview {
                    ui.data_mut(|d| d.insert_temp(return_key, true));
                    review(ui, preview, &mut intents);
                    return;
                }
                let returning =
                    ui.data_mut(|d| d.remove_temp::<bool>(return_key).unwrap_or_default());
                ui.heading(&view.title);
                choice_row(ui, &page.primary, true, &mut intents);
                ui.separator();
                let route = page.primary.selected;
                let previous = egui::Id::new("inspection-route");
                let changed = ui.data_mut(|d| {
                    let old = d.get_temp::<Id>(previous);
                    d.insert_temp(previous, route);
                    old != Some(route)
                });
                let memory = egui::Id::new(("inspection-focus", route));
                let restore = changed
                    .then(|| ui.data(|d| d.get_temp::<egui::Id>(memory)))
                    .flatten();
                let mut targets = vec![];
                let body_height = if page.action.is_some() {
                    let button_height = ui.spacing().interact_size.y.max(
                        ui.text_style_height(&egui::TextStyle::Button)
                            + 2.0 * ui.spacing().button_padding.y,
                    );
                    (ui.available_height() - button_height - ui.spacing().item_spacing.y).max(0.0)
                } else {
                    ui.available_height()
                };
                inspection_scroll(ui)
                    .id_salt(("inspection-body", route))
                    .max_height(body_height)
                    .auto_shrink([false, page.action.is_none()])
                    .show(ui, |ui| {
                        for group in &page.local {
                            targets.extend(choice_row(ui, group, false, &mut intents));
                        }
                        if page.results.is_none() && !view.message.is_empty() {
                            ui.label(egui::RichText::new(&view.message).monospace());
                        }
                        if let Some(table) = &page.results {
                            results_table(ui, table, &view.message, &mut intents, &mut targets);
                        }
                        if !page.properties.is_empty() {
                            property_rows(ui, &page.properties, &mut intents, &mut targets);
                        }
                    });
                if let Some((id, label)) = &page.action {
                    let button = ui.button(label);
                    if returning {
                        button.request_focus();
                    }
                    targets.push(button.id);
                    if button.clicked() {
                        intents.push(Intent::Activate(id));
                    }
                }
                if let Some(id) = restore
                    .filter(|id| targets.contains(id))
                    .or_else(|| changed.then(|| targets.first().copied()).flatten())
                {
                    ui.memory_mut(|m| m.request_focus(id));
                }
                if let Some(id) = ui.memory(|m| m.focused()).filter(|id| targets.contains(id)) {
                    ui.data_mut(|d| d.insert_temp(memory, id));
                }
                return;
            }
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
