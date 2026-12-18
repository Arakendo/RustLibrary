//! Synthetic record browser. Only the consumer resolves an exact value.
use crate::localization::Locale;
use crate::model::*;
use crate::results::{Action, Page, Request, Row, Table};

pub struct Inspector {
    pending: Option<Preview>,
    serial: u64,
    generation: u64,
    available: bool,
    history: Vec<PreviewKey>,
    table: Table,
    route: Id,
    sample: Id,
    revision: Id,
    status: String,
    pub closing: bool,
    pub locale: Locale,
}
impl Default for Inspector {
    fn default() -> Self {
        Self {
            pending: None,
            serial: 0,
            generation: 1,
            available: true,
            history: vec![],
            table: Table {
                detail: None,
                id: "results",
                columns: vec!["Key".into(), "Name".into(), "Payload".into()],
                sources: vec!["Transactions".into(), "Catalog".into()],
                filters: vec!["All".into(), "Odd".into()],
                limit: 8,
                request: Request {
                    serial: 0,
                    context: "Transactions".into(),
                    revision: 5,
                    query: "All".into(),
                    descending: false,
                    cursor: 0,
                },
                page: Page::default(),
                busy: false,
                error: None,
                selected: None,
            },
            route: "samples",
            sample: "0",
            revision: "5",
            status: String::new(),
            closing: false,
            locale: Locale::English,
        }
    }
}
fn choice(id: Id, label: &str, selected: Id, keys: &[Id]) -> Choice {
    Choice {
        id,
        label: label.into(),
        selected,
        options: keys
            .iter()
            .map(|&key| OptionItem {
                key,
                label: format!("{}{}", key[..1].to_ascii_uppercase(), &key[1..]),
                disabled: (key == "export").then(|| "Export unavailable in this fixture".into()),
            })
            .collect(),
    }
}
fn digest(last: char) -> String {
    format!("{}{last}", "a".repeat(63))
}
// Consumer data. Never pass the source record to a renderer or command bridge.
struct Record {
    name: String,
    private: Option<String>,
}
impl Record {
    fn private_display(&self) -> DisplayValue {
        match self.private {
            Some(_) => DisplayValue::Omitted,
            None => DisplayValue::Unavailable,
        }
    }
}

#[test]
fn private_value_exists_before_projection() {
    let record = Inspector::default().record();
    assert_eq!(record.private.as_deref(), Some("WITHHELD-0-5-93"));
    assert!(matches!(record.private_display(), DisplayValue::Omitted));
}

impl Inspector {
    fn record(&self) -> Record {
        Record {
            name: format!("Sample {} / revision {}", self.sample, self.revision),
            private: Some(format!("WITHHELD-{}-{}-93", self.sample, self.revision)),
        }
    }
    pub fn history(&self) -> &[PreviewKey] {
        &self.history
    }
    fn binding(&self) -> PreviewKey {
        PreviewKey {
            serial: self.serial,
            subject: format!("Sample {}", self.sample),
            parent: self.revision.parse().unwrap(),
            dependencies: vec![("Source".into(), self.generation)],
        }
    }
    /// Consumer notification, independent of blocked background UI commands.
    pub fn source_changed(&mut self, parent: Id, available: bool) -> Result<(), String> {
        if !matches!(parent, "1" | "2" | "3" | "4" | "5") {
            return Err("Unknown parent".into());
        }
        self.generation = self
            .generation
            .checked_add(1)
            .ok_or("Source revisions exhausted")?;
        self.available = available;
        self.revision = parent;
        if self.pending.take().is_some() {
            self.status = "Source changed. Review again.".into();
        }
        if self.route == "overview" {
            let mut req = self.table.request.clone();
            req.revision = parent.parse().unwrap();
            self.fetch(req);
        }
        Ok(())
    }
    pub fn page(&self) -> Inspection {
        let primary = choice(
            "sections",
            "Section",
            self.route,
            &["samples", "revisions", "overview", "details", "actions"],
        );
        let local = match self.route {
            "samples" => vec![choice(
                "sample",
                "Sample",
                self.sample,
                &["0", "1", "2", "3", "4", "5", "6"],
            )],
            "revisions" => vec![choice(
                "revision",
                "Revision",
                self.revision,
                &["1", "2", "3", "4", "5"],
            )],
            "actions" => vec![choice(
                "operation",
                "Operation",
                "review",
                &["review", "export"],
            )],
            _ => vec![],
        };
        use DisplayValue::*;
        let record = self.record();
        let private = record.private_display();
        let properties = [
            ("record", "Record", Text(record.name)),
            ("digest", "Digest", Text(digest('1'))),
            ("reference", "Reference", Text(digest('2'))),
            ("label", "Étiquette", Text("東京\tA\u{1b}[31m".into())),
            ("size", "Size", Text("64".into())),
            ("summary", "Summary", Shortened("Generated record".into())),
            ("empty", "Note", Empty),
            ("unavailable", "Source", Unavailable),
            ("omitted", "Private", private),
        ]
        .into_iter()
        .map(|(id, label, value)| Property {
            id,
            label: label.into(),
            value,
            unit: (id == "size").then(|| "bytes".into()),
            qualification: (id == "size").then(|| "synthetic".into()),
            inspect: id == "digest",
            copy: id == "digest",
        })
        .collect();
        let results = (self.route == "overview").then(|| self.table.clone());
        let properties = if results.is_some() {
            vec![]
        } else {
            properties
        };
        Inspection {
            action: (self.route == "actions").then(|| ("preview", "Preview publication".into())),
            preview: self.pending.clone(),
            results,
            primary,
            local,
            properties,
        }
    }
    pub fn view(&self) -> View {
        View {
            inspection: Some(self.page()),
            title: "Record inspector".into(),
            layout: LayoutHints {
                width: FormWidth::Fill,
                ..Default::default()
            },
            controls: vec![],
            message: self.status.clone(),
            progress: None,
            confirmation: None,
        }
    }
    pub fn command(&mut self, intent: Intent) -> Result<String, String> {
        if self.closing {
            return Err("Inspector closed".into());
        }
        if let Intent::Decide(key, yes) = intent {
            if self.pending.as_ref().map(|p| &p.key) != Some(&key)
                || key != self.binding()
                || !self.available
            {
                return Err("Expired preview".into());
            }
            self.pending = None;
            if !yes {
                return Ok("Publication cancelled".into());
            }
            self.history.push(key);
            return Ok(format!(
                "Mock publication recorded · {} total",
                self.history.len()
            ));
        }
        if self.pending.is_some() {
            if intent == Intent::RequestClose {
                self.pending = None;
                return Ok("Publication cancelled".into());
            }
            return Err("Resolve the current preview first".into());
        }
        let page = self.page();
        match intent {
            Intent::Activate("preview") if self.route == "actions" => {
                if !self.available {
                    return Err("Source unavailable".into());
                }
                self.serial = self
                    .serial
                    .checked_add(1)
                    .ok_or("Preview identities exhausted")?;
                let preview=Preview{key:self.binding(),title:"Review publication".into(),
                    effect:"Append this record to the in-memory publication history. No files are written.".into(),
                    fields:vec![("Destination".into(),"Session history".into()),("Prior publications".into(),self.history.len().to_string()),
                    ("Digest".into(),digest('1')),("Reference".into(),digest('2')),
                    ("Scope".into(),"Selected sample only. Previous publications remain available for the rest of this session.".into())],
                    accept:"Publish mock".into(),cancel:"Cancel".into()};
                let summary = preview.lines().join("\n");
                self.pending = Some(preview);
                return Ok(summary);
            }
            Intent::Results(request, action) => return self.results_command(request, action),
            Intent::Navigate(key) => {
                page.primary.choose(key, true)?;
                self.route = key;
                if key == "overview" {
                    let mut req = self.table.request.clone();
                    req.revision = self.revision.parse().unwrap();
                    self.fetch(req);
                    return Ok(self.table.summary());
                }
            }
            Intent::Select(id, key) => {
                let group = page
                    .local
                    .iter()
                    .find(|c| c.id == id)
                    .ok_or("Inactive choice")?;
                group.choose(key, false)?;
                match id {
                    "sample" => self.sample = key,
                    "revision" => self.revision = key,
                    "operation" => {}
                    _ => return Err("Unknown choice".into()),
                }
            }
            Intent::Inspect(id) | Intent::CopyValue(id) => {
                let field = page
                    .properties
                    .iter()
                    .find(|p| p.id == id)
                    .ok_or("Unknown property")?;
                if matches!(intent, Intent::CopyValue(_)) && !field.copy {
                    return Err("Copy disabled".into());
                }
                if !field.inspect || id != "digest" {
                    return Err("Exact value unavailable".into());
                }
                return Ok(digest('1'));
            }
            Intent::RequestClose => self.closing = true,
            _ => return Err("Unsupported command".into()),
        }
        Ok(format!(
            "{} / sample {} / revision {}",
            self.route, self.sample, self.revision
        ))
    }
    pub fn copy_value(&mut self, id: Id) -> Option<String> {
        match self.command(Intent::CopyValue(id)) {
            Ok(value) => {
                self.status = "Copy requested".into();
                Some(value)
            }
            Err(reason) => {
                self.status = reason;
                None
            }
        }
    }
    pub fn intent(&mut self, intent: Intent) {
        if let Intent::Results(request, _) = &intent {
            if self.route != "overview" || self.table.busy || request != &self.table.request {
                return;
            }
        }
        self.status = self.command(intent).unwrap_or_else(|reason| reason);
        if self.route == "overview" && self.status == self.table.summary() {
            self.status.clear();
        }
    }
}

impl Inspector {
    /// Parse public keys against the current view without leaking CLI strings.
    pub fn execute(&mut self, verb: &str, key: &str) -> Result<String, String> {
        crate::browser::Browser::execute(self, verb, key)
    }
}

impl Inspector {
    // Compute only the requested slice, including for the reversed and odd-only queries.
    fn fetch(&mut self, request: Request) {
        let r = self.table.begin(request);
        let catalog = r.context == "Catalog";
        let size: usize = if catalog { 37 } else { 454 };
        let odd = r.query == "Odd";
        let total = if odd { size.div_ceil(2) } else { size };
        let end = (r.cursor + self.table.limit).min(total);
        let rows = (r.cursor..end)
            .map(|offset| {
                let index = if r.descending {
                    total - 1 - offset
                } else {
                    offset
                };
                let n = if odd { 2 * index + 1 } else { index + 1 };
                let key = format!("{}-{n:03}", if catalog { "C" } else { "T" });
                let label = if catalog {
                    format!("Asset {}", n.div_ceil(2))
                } else {
                    format!("Transaction {n}")
                };
                Row {
                    disabled: None,
                    key: key.clone(),
                    cells: vec![key, label, format!("Block {}", n.div_ceil(2))],
                }
            })
            .collect();
        self.table.deliver(
            &r,
            Ok(Page {
                rows,
                total: Some(total),
                next: (end < total).then_some(end),
            }),
        );
    }
    fn results_command(&mut self, mut request: Request, action: Action) -> Result<String, String> {
        if self.route != "overview" || self.table.busy || self.table.request != request {
            return Err("Obsolete results".into());
        }
        let opening = matches!(action, Action::Activate(_) | Action::Follow { .. });
        if let Some(message) = self.table.apply(&mut request, action)? {
            if opening {
                crate::browser::describe(&mut self.table, "Record", "Selected", "Paired");
            }
            return Ok(message);
        }
        self.fetch(request);
        Ok(self.table.summary())
    }
}
