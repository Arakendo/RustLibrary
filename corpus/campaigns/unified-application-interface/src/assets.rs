//! Independent generated asset archive. No backend or product dependencies.
use crate::{
    browser::Browser,
    model::*,
    results::{Action, Page, Request, Row, Table},
};

pub struct Assets {
    section: Id,
    variant: Id,
    asset: String,
    table: Table,
    serial: u64,
    pending: Option<Preview>,
    pins: Vec<PreviewKey>,
    message: String,
    closed: bool,
}
impl Default for Assets {
    fn default() -> Self {
        Self {
            section: "metadata",
            variant: "original",
            asset: "A-001".into(),
            serial: 0,
            pending: None,
            pins: vec![],
            message: String::new(),
            closed: false,
            table: Table {
                detail: None,
                id: "inventory",
                columns: vec!["Code".into(), "Title".into(), "Format".into()],
                sources: vec!["Archive".into()],
                filters: vec!["All".into(), "PNG".into()],
                limit: 6,
                request: Request {
                    serial: 0,
                    context: "Archive".into(),
                    revision: 12,
                    query: "All".into(),
                    descending: false,
                    cursor: 0,
                },
                page: Page::default(),
                busy: false,
                error: None,
                selected: None,
            },
        }
    }
}
fn group(id: Id, label: &str, selected: Id, items: &[(Id, &str)]) -> Choice {
    Choice {
        id,
        label: label.into(),
        selected,
        options: items
            .iter()
            .map(|&(key, label)| OptionItem {
                key,
                label: label.into(),
                disabled: None,
            })
            .collect(),
    }
}
impl Assets {
    fn fetch(&mut self, request: Request) {
        let req = self.table.begin(request);
        let png = req.query == "PNG";
        let total = if png { 16 } else { 32 };
        let end = (req.cursor + self.table.limit).min(total);
        let rows = (req.cursor..end)
            .map(|i| {
                let i = if req.descending { total - 1 - i } else { i };
                let n = if png { i / 2 * 4 + i % 2 + 1 } else { i + 1 };
                let key = format!("A-{n:03}");
                Row {
                    disabled: None,
                    key: key.clone(),
                    cells: vec![
                        key,
                        format!("Tile {}", n.div_ceil(2)),
                        if (n - 1) % 4 < 2 { "PNG" } else { "SVG" }.into(),
                    ],
                }
            })
            .collect();
        self.table.deliver(
            &req,
            Ok(Page {
                rows,
                total: Some(total),
                next: (end < total).then_some(end),
            }),
        );
    }
    fn fingerprint(&self) -> String {
        format!("{}-{}-{}", self.asset, self.variant, "b".repeat(40))
    }
    fn page(&self) -> Inspection {
        let browse = self.section == "library";
        let primary = group(
            "workspace",
            "Workspace",
            self.section,
            &[
                ("metadata", "Metadata"),
                ("library", "Library"),
                ("shelf", "Shelf"),
            ],
        );
        let local = if self.section == "metadata" {
            vec![group(
                "rendition",
                "Rendition",
                self.variant,
                &[("original", "Original"), ("thumbnail", "Thumbnail")],
            )]
        } else {
            vec![]
        };
        let properties = if browse {
            vec![]
        } else {
            [
                ("code", "Asset", self.asset.clone()),
                ("signature", "Fingerprint", self.fingerprint()),
                ("owner", "Steward", "Studio".into()),
                ("pinned", "Pins", self.pins.len().to_string()),
            ]
            .into_iter()
            .map(|(id, label, value)| Property {
                id,
                label: label.into(),
                value: DisplayValue::Text(value),
                unit: None,
                qualification: None,
                copy: id == "signature",
                inspect: id == "signature",
            })
            .collect()
        };
        Inspection {
            primary,
            local,
            properties,
            results: browse.then(|| self.table.clone()),
            preview: self.pending.clone(),
            action: (self.section == "shelf").then(|| ("pin", "Preview pin".into())),
        }
    }
    fn binding(&self) -> PreviewKey {
        PreviewKey {
            serial: self.serial,
            subject: format!("{} / {}", self.asset, self.variant),
            parent: self.table.request.revision,
            dependencies: vec![("Shelf".into(), self.pins.len() as u64)],
        }
    }
}
impl Browser for Assets {
    fn view(&self) -> View {
        View {
            title: "Asset archive".into(),
            layout: LayoutHints {
                width: FormWidth::Fill,
                ..Default::default()
            },
            inspection: Some(self.page()),
            controls: vec![],
            message: self.message.clone(),
            confirmation: None,
            progress: None,
        }
    }
    fn closed(&self) -> bool {
        self.closed
    }
    fn preview_alias(&self) -> Id {
        "pin"
    }
    fn command(&mut self, intent: Intent) -> Result<String, String> {
        if self.closed {
            return Err("Archive closed".into());
        }
        if let Intent::Decide(key, accept) = intent {
            if self.pending.as_ref().map(|p| &p.key) != Some(&key) || key != self.binding() {
                return Err("Expired preview".into());
            }
            self.pending = None;
            if !accept {
                return Ok("Pin cancelled".into());
            }
            self.pins.push(key);
            return Ok(format!("Pinned {} · {} total", self.asset, self.pins.len()));
        }
        if intent == Intent::RequestClose {
            if self.pending.take().is_some() {
                return Ok("Pin cancelled".into());
            }
            self.closed = true;
            return Ok("Closed".into());
        }
        if self.pending.is_some() {
            return Err("Resolve the current preview first".into());
        }
        match intent {
            Intent::Navigate(route) => {
                self.page().primary.choose(route, true)?;
                self.section = route;
                if route == "library" {
                    self.fetch(self.table.request.clone());
                }
                Ok(String::new())
            }
            Intent::Select("rendition", key) if self.section == "metadata" => {
                self.page().local[0].choose(key, false)?;
                self.variant = key;
                Ok(key.into())
            }
            Intent::Inspect(id) | Intent::CopyValue(id) => {
                let field = self
                    .page()
                    .properties
                    .into_iter()
                    .find(|p| p.id == id)
                    .ok_or("Unknown property")?;
                if matches!(intent, Intent::CopyValue(_)) && !field.copy {
                    return Err("Copy disabled".into());
                }
                if !field.inspect {
                    return Err("Exact value unavailable".into());
                }
                Ok(self.fingerprint())
            }
            Intent::Results(mut req, action) if self.section == "library" => {
                let open = matches!(action, Action::Activate(_) | Action::Follow { .. });
                if let Some(message) = self.table.apply(&mut req, action)? {
                    if open {
                        crate::browser::describe(&mut self.table, "Asset", "Selected", "Paired");
                        self.asset = self.table.selected.clone().ok_or("No selection")?;
                    }
                    return Ok(message);
                }
                self.fetch(req);
                Ok(self.table.summary())
            }
            Intent::Activate("pin") if self.section == "shelf" => {
                self.serial = self
                    .serial
                    .checked_add(1)
                    .ok_or("Preview identities exhausted")?;
                let preview = Preview {
                    key: self.binding(),
                    title: "Review pin".into(),
                    effect: "Add this rendition to the session shelf.".into(),
                    fields: vec![("Fingerprint".into(), self.fingerprint())],
                    accept: "Pin asset".into(),
                    cancel: "Cancel".into(),
                };
                let summary = preview.lines().join("\n");
                self.pending = Some(preview);
                Ok(summary)
            }
            _ => Err("Unsupported archive command".into()),
        }
    }
    fn intent(&mut self, i: Intent) {
        self.message = self.command(i).unwrap_or_else(|e| e);
        if self.section == "library" && self.message == self.table.summary() {
            self.message.clear();
        }
    }
    fn copy_value(&mut self, id: Id) -> Option<String> {
        match self.command(Intent::CopyValue(id)) {
            Ok(value) => {
                self.message = "Copy requested".into();
                Some(value)
            }
            Err(e) => {
                self.message = e;
                None
            }
        }
    }
}
