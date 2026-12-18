//! A bounded snapshot and context-bound actions. The consumer supplies pages.
use crate::model::{Id, Intent};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub serial: u64,
    pub context: String,
    pub revision: u64,
    pub query: String,
    pub descending: bool,
    pub cursor: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub key: String,
    pub cells: Vec<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    pub rows: Vec<Row>,
    pub total: Option<usize>,
    pub next: Option<usize>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Select(String),
    Activate(String),
    Next,
    Previous,
    Reverse,
    Filter(String),
    Source(String),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    pub id: Id,
    pub columns: Vec<String>,
    pub sources: Vec<String>,
    pub filters: Vec<String>,
    pub request: Request,
    pub page: Page,
    pub selected: Option<String>,
    pub busy: bool,
    pub error: Option<String>,
    pub limit: usize,
}
impl Table {
    pub fn intent(&self, action: Action) -> Intent {
        Intent::Results(self.request.clone(), action)
    }
    pub fn selected_index(&self) -> Option<usize> {
        let key = self.selected.as_ref()?;
        self.page.rows.iter().position(|row| &row.key == key)
    }
    pub fn summary(&self) -> String {
        if self.busy {
            return "Loading…".into();
        }
        if let Some(e) = &self.error {
            return format!("Error: {}", crate::model::visible(e));
        }
        let start = self.request.cursor;
        let count = self.page.rows.len();
        let range = if count == 0 {
            "No rows".into()
        } else {
            format!("{}–{}", start + 1, start + count)
        };
        let total = self
            .page
            .total
            .map(|n| format!(" of {n}"))
            .unwrap_or_default();
        let missing = if self.selected.is_some() && self.selected_index().is_none() {
            " · selection off page"
        } else {
            ""
        };
        format!("{range}{total}{missing}")
    }
    pub fn begin(&mut self, mut request: Request) -> Request {
        request.serial = self
            .request
            .serial
            .checked_add(1)
            .expect("request identity exhausted");
        if request.context != self.request.context || request.revision != self.request.revision {
            self.selected = None;
        }
        self.request = request.clone();
        self.busy = true;
        self.error = None;
        self.page = Page::default();
        request
    }
    pub fn deliver(&mut self, request: &Request, result: Result<Page, String>) -> bool {
        if !self.busy || request != &self.request {
            return false;
        }
        self.busy = false;
        match result {
            Ok(page) => {
                let mut keys = std::collections::HashSet::new();
                if page.rows.len() > self.limit
                    || page.rows.iter().any(|r| {
                        r.key.is_empty()
                            || !keys.insert(&r.key)
                            || r.cells.len() != self.columns.len()
                    })
                {
                    self.error = Some("Invalid results page".into());
                } else {
                    self.page = page;
                }
            }
            Err(e) => self.error = Some(e),
        }
        true
    }
}

impl Table {
    /// A returned message completes a row action. Otherwise fetch the updated request.
    pub fn apply(
        &mut self,
        request: &mut Request,
        action: Action,
    ) -> Result<Option<String>, String> {
        if self.busy || *request != self.request {
            return Err("Obsolete results".into());
        }
        match action {
            Action::Select(ref key) | Action::Activate(ref key) => {
                let row = self
                    .page
                    .rows
                    .iter()
                    .find(|r| &r.key == key)
                    .ok_or("Row unavailable")?;
                if matches!(action, Action::Activate(_)) {
                    if self.selected.as_ref() != Some(key) {
                        return Err("Select this row first".into());
                    }
                    return Ok(Some(row.cells.join(" / ")));
                }
                self.selected = Some(key.clone());
                return Ok(Some(format!("Selected {key}")));
            }
            Action::Next => request.cursor = self.page.next.ok_or("Last page")?,
            Action::Previous => {
                request.cursor = request.cursor.checked_sub(self.limit).ok_or("First page")?
            }
            Action::Reverse => {
                request.descending = !request.descending;
                request.cursor = 0;
            }
            Action::Filter(q) => {
                if !self.filters.contains(&q) {
                    return Err("Unknown filter".into());
                }
                request.query = q;
                request.cursor = 0;
            }
            Action::Source(c) => {
                if !self.sources.contains(&c) {
                    return Err("Unknown source".into());
                }
                request.context = c;
                request.cursor = 0;
            }
        }

        Ok(None)
    }
}
