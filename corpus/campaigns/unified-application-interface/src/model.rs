//! Renderer-independent view and intent vocabulary.
pub type Id = &'static str;

#[derive(Clone, Debug, PartialEq)]
pub struct ListItem {
    pub id: Id,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Control {
    Text {
        id: Id,
        label: String,
        value: String,
    },
    Toggle {
        id: Id,
        label: String,
        value: bool,
    },
    List {
        id: Id,
        label: String,
        items: Vec<ListItem>,
        selected: Option<Id>,
    },
    Action {
        id: Id,
        label: String,
        enabled: bool,
    },
}
impl Control {
    pub fn id(&self) -> Id {
        match self {
            Self::Text { id, .. }
            | Self::Toggle { id, .. }
            | Self::List { id, .. }
            | Self::Action { id, .. } => id,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Confirmation {
    pub title: String,
    pub message: String,
    pub accept: String,
    pub dismiss: String,
}
/// Negotiable presentation preferences; never validation or authorization policy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Density {
    Compact,
    #[default]
    Comfortable,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FormWidth {
    Compact,
    #[default]
    Reading,
    Fill,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayoutHints {
    pub density: Density,
    pub width: FormWidth,
    pub inline_actions: bool,
    /// Prefer a fixed heading and trailing action/status region when space permits.
    pub dock_actions: bool,
}
impl Default for LayoutHints {
    fn default() -> Self {
        Self {
            density: Density::Comfortable,
            width: FormWidth::Reading,
            inline_actions: true,
            dock_actions: true,
        }
    }
}
#[derive(Clone, Debug)]
pub struct View {
    pub layout: LayoutHints,
    pub title: String,
    pub controls: Vec<Control>,
    pub message: String,
    pub progress: Option<u8>,
    pub confirmation: Option<Confirmation>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Intent {
    Edit(Id, String),
    Toggle(Id, bool),
    Select(Id, Id),
    Activate(Id),
    Confirm(bool),
    RequestClose,
}

/// A frame can have multiple rendering passes. Collect intents once, then consume
/// outside rendering. Identical activations within one frame are coalesced; the latest draft
/// value for each field wins. Distinct frames remain independent.
#[derive(Default)]
pub struct IntentBatch {
    frame: Option<u64>,
    pending: Vec<Intent>,
}
impl IntentBatch {
    pub fn begin(&mut self, frame: u64) -> Vec<Intent> {
        if self.frame == Some(frame) {
            return Vec::new();
        }
        self.frame = Some(frame);
        {
            let mut events = std::mem::take(&mut self.pending);
            // A repeated pass can observe the same field after an activation was
            // already collected. Commit final draft values before submit intents.
            events.sort_by_key(|event| {
                !matches!(
                    event,
                    Intent::Edit(..) | Intent::Toggle(..) | Intent::Select(..)
                )
            });
            events
        }
    }
    pub fn push(&mut self, intent: Intent) {
        match &intent {
            Intent::Edit(id, _) | Intent::Toggle(id, _) | Intent::Select(id, _) => {
                self.pending.retain(|old| !matches!(old, Intent::Edit(old_id, _) | Intent::Toggle(old_id, _) | Intent::Select(old_id, _) if old_id == id));
                self.pending.push(intent);
            }
            _ if !self.pending.contains(&intent) => self.pending.push(intent),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn final_selection_precedes_submit_across_passes() {
        let mut batch = IntentBatch::default();
        batch.begin(0);
        batch.push(Intent::Select("profile", "development"));
        batch.push(Intent::Activate("save"));
        batch.push(Intent::Select("profile", "release"));
        batch.push(Intent::Select("profile", "release"));
        assert_eq!(
            batch.begin(1),
            vec![
                Intent::Select("profile", "release"),
                Intent::Activate("save")
            ]
        );
    }
    #[test]
    fn last_edit_wins_and_is_delivered_before_submit() {
        let mut batch = IntentBatch::default();
        batch.begin(0);
        batch.push(Intent::Edit("name", "A".into()));
        batch.push(Intent::Activate("save"));
        batch.push(Intent::Edit("name", "B".into()));
        batch.push(Intent::Edit("name", "A".into()));
        batch.push(Intent::Activate("save"));
        assert_eq!(
            batch.begin(1),
            vec![Intent::Edit("name", "A".into()), Intent::Activate("save")]
        );
    }
}
