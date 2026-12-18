//! Registration and a shared command bridge for generated inspection consumers.
use crate::{assets::Assets, inspector::Inspector, model::*, results::Action};

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum Fixture {
    Records,
    Assets,
}
impl Fixture {
    pub fn flag(arg: &str) -> Option<Self> {
        match arg {
            "--inspector" => Some(Self::Records),
            "--assets" => Some(Self::Assets),
            _ => None,
        }
    }
    pub fn build(self) -> Box<dyn Browser> {
        match self {
            Self::Records => Box::<Inspector>::default(),
            Self::Assets => Box::<Assets>::default(),
        }
    }
}
pub trait Browser {
    fn view(&self) -> View;
    fn command(&mut self, intent: Intent) -> Result<String, String>;
    fn intent(&mut self, intent: Intent);
    fn copy_value(&mut self, id: Id) -> Option<String>;
    fn closed(&self) -> bool;
    fn preview_alias(&self) -> Id;
    fn execute(&mut self, verb: &str, key: &str) -> Result<String, String> {
        let page = self.view().inspection.ok_or("No inspection page")?;
        if (verb, key) == ("show", "detail") {
            let t = page.results.ok_or("No results")?;
            let d = t.current_detail().ok_or("No detail")?;
            let mut lines = t.detail_lines();
            lines.extend(d.related.iter().map(|k| format!("Related: {}", visible(k))));
            return Ok(lines.join("\n"));
        }
        self.command(parse(&page, self.preview_alias(), verb, key)?)
    }
}
impl Browser for Inspector {
    fn view(&self) -> View {
        Inspector::view(self)
    }
    fn command(&mut self, i: Intent) -> Result<String, String> {
        Inspector::command(self, i)
    }
    fn intent(&mut self, i: Intent) {
        Inspector::intent(self, i)
    }
    fn copy_value(&mut self, id: Id) -> Option<String> {
        Inspector::copy_value(self, id)
    }
    fn closed(&self) -> bool {
        self.closing
    }
    fn preview_alias(&self) -> Id {
        "publication"
    }
}
pub(crate) fn parse(page: &Inspection, alias: Id, verb: &str, key: &str) -> Result<Intent, String> {
    let intent = match verb {
        "preview" if key == alias => Intent::Activate(page.action.as_ref().ok_or("No action")?.0),
        "accept" | "cancel" => {
            let serial = key
                .parse::<u64>()
                .map_err(|_| "Expected numeric preview ID")?;
            let preview = page
                .preview
                .as_ref()
                .filter(|p| p.key.serial == serial)
                .ok_or("Expired preview")?;
            Intent::Decide(preview.key.clone(), verb == "accept")
        }
        "back" | "follow" => {
            let t = page.results.as_ref().ok_or("No results")?;
            let from = t.current_detail().ok_or("No detail")?.key.clone();
            t.intent(if verb == "back" {
                Action::Back(key.into())
            } else {
                Action::Follow {
                    from,
                    to: key.into(),
                }
            })
        }
        "source" | "filter" | "row" | "open" | "sort" | "page" => page
            .results
            .as_ref()
            .ok_or("No results")?
            .intent(match (verb, key) {
                ("source", k) => Action::Source(k.into()),
                ("filter", k) => Action::Filter(k.into()),
                ("row", k) => Action::Select(k.into()),
                ("open", k) => Action::Activate(k.into()),
                ("sort", "reverse") => Action::Reverse,
                ("page", "next") => Action::Next,
                ("page", "previous") => Action::Previous,
                _ => return Err("Unknown table command".into()),
            }),
        "route" => page.primary.choose(key, true)?,
        "choose" => page
            .local
            .first()
            .ok_or("No local choice")?
            .choose(key, false)?,
        "inspect" | "copy" => {
            let field = page
                .properties
                .iter()
                .find(|p| p.id == key)
                .ok_or("Unknown property")?;
            if verb == "copy" {
                Intent::CopyValue(field.id)
            } else {
                Intent::Inspect(field.id)
            }
        }
        _ => return Err("Expected route, choose, inspect or copy".into()),
    };
    Ok(intent)
}

// Generated evidence only. No domain comparisons or links in the adapters.
pub(crate) fn describe(table: &mut crate::results::Table, scope: &str, left: &str, right: &str) {
    use crate::results::{Comparison, Detail, Status};
    use DisplayValue::*;
    let Some(row) = table.openable() else { return };
    let index = table.selected_index().unwrap();
    let neighbor = table.page.rows.get(index ^ 1);
    let left = format!("{left} · {}", row.key);
    let right = neighbor.map_or_else(|| right.to_owned(), |r| format!("{right} · {}", r.key));
    let compare = |field: &str, a, b, assessment: &str| Comparison {
        field: field.into(),
        left: (left.clone(), a),
        right: (right.clone(), b),
        assessment: assessment.into(),
    };
    let name = Text(row.cells[1].clone());
    let other = neighbor.map_or(Unavailable, |r| Text(r.cells[1].clone()));
    let payload = neighbor.map_or(Unavailable, |r| Text(r.cells[2].clone()));
    let assessment = match neighbor {
        Some(r) if row.cells[2] == r.cells[2] => "Unchanged",
        Some(_) => "Changed",
        None => "Unknown",
    };
    let revision = format!("Revision {}", table.request.revision);
    table.detail = Some(Detail {
        request: table.request.clone(),
        key: row.key.clone(),
        statuses: vec![
            Status {
                text: "Generated data".into(),
                scope: scope.into(),
                revision: revision.clone(),
                emphasis: true,
            },
            Status {
                text: "Session only".into(),
                scope: table.request.context.clone(),
                revision,
                emphasis: false,
            },
        ],
        comparisons: vec![
            compare(
                "Identity",
                name,
                other,
                if neighbor.is_some() {
                    "Changed"
                } else {
                    "Unknown"
                },
            ),
            compare("Value", Text(row.cells[2].clone()), payload, assessment),
            compare("Note", Empty, Unavailable, "Unknown"),
            compare("Private", Omitted, Omitted, "Unknown"),
        ],
        related: table
            .page
            .rows
            .iter()
            .filter(|r| r.key != row.key)
            .take(2)
            .map(|r| r.key.clone())
            .collect(),
    });
}
