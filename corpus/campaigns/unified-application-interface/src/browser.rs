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
