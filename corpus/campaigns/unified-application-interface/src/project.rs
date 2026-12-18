use crate::localization::{Catalog, Locale, Message};
// The consumer: only shared view vocabulary and typed domain operations.
use crate::model::{Confirmation, Control, Intent, LayoutHints, ListItem, View};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BuildProfile {
    #[default]
    Development,
    Release,
    Test,
}
impl BuildProfile {
    pub fn id(self) -> &'static str {
        match self {
            Self::Development => "development",
            Self::Release => "release",
            Self::Test => "test",
        }
    }
    pub fn parse(id: &str) -> Result<Self, Message> {
        match id {
            "development" => Ok(Self::Development),
            "release" => Ok(Self::Release),
            "test" => Ok(Self::Test),
            _ => Err(Message::new("profile-invalid")),
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Settings {
    pub profile: BuildProfile,
    pub name: String,
    pub backups: bool,
    pub description: String,
}
#[derive(Clone, Debug)]
pub enum Command {
    Save(Settings),
    Cancel,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperationEvent {
    Progress(u8),
    Completed,
    Failed,
}
#[derive(Clone, Debug)]
struct Pending {
    id: u64,
    settings: Settings,
    progress: u8,
}
enum Decision {
    Save(Settings),
    Close,
}

pub struct Project {
    pub layout: LayoutHints,
    pub draft: Settings,
    pub saved: Option<Settings>,
    pub executions: u32,
    pub message: Message,
    catalog: Catalog,
    pub extended: bool,
    confirmation: Option<Decision>,
    closing: bool,
    pending: Option<Pending>,
    next_operation: u64,
}
impl Default for Project {
    fn default() -> Self {
        Self {
            layout: LayoutHints::default(),
            catalog: Catalog::default(),
            draft: Settings {
                profile: Default::default(),
                name: String::new(),
                backups: false,
                description: String::new(),
            },
            saved: None,
            executions: 0,
            message: Message::new("name-hint"),
            extended: false,
            confirmation: None,
            closing: false,
            pending: None,
            next_operation: 1,
        }
    }
}
impl Project {
    pub fn new(extended: bool) -> Self {
        Self {
            extended,
            ..Self::default()
        }
    }
    /// Replace presentation resources only; preserve locale and all domain state.
    pub fn install_catalog(&mut self, mut catalog: Catalog) {
        catalog.set_locale(self.catalog.locale());
        self.catalog = catalog;
    }
    pub fn localize(&self, message: &Message) -> String {
        self.catalog.resolve(message).text
    }
    pub fn locale(&self) -> Locale {
        self.catalog.locale()
    }
    pub fn set_locale(&mut self, locale: Locale) {
        self.catalog.set_locale(locale);
    }
    pub fn view(&self) -> View {
        let mut controls = vec![
            Control::Text {
                id: "name",
                label: self.catalog.text("project-name"),
                value: self.draft.name.clone(),
            },
            Control::Toggle {
                id: "backups",
                label: self.catalog.text("backups"),
                value: self.draft.backups,
            },
        ];
        // Extension experiment: existing adapters learn nothing about this field.
        if self.extended {
            controls.push(Control::Text {
                id: "description",
                label: self.catalog.text("description"),
                value: self.draft.description.clone(),
            });
        }
        controls.push(Control::List {
            id: "profile",
            label: self.catalog.text("profile"),
            items: vec![
                ListItem {
                    id: "development",
                    label: self.catalog.text("development"),
                },
                ListItem {
                    id: "release",
                    label: self.catalog.text("release"),
                },
                ListItem {
                    id: "test",
                    label: self.catalog.text("test"),
                },
            ],
            selected: Some(self.draft.profile.id()),
        });
        controls.push(Control::Action {
            id: "save",
            label: self.catalog.text("save"),
            enabled: self.pending.is_none(),
        });
        controls.push(Control::Action {
            id: "cancel",
            label: self.catalog.text("cancel"),
            enabled: self.pending.is_some(),
        });
        controls.push(Control::Action {
            id: "close",
            label: self.catalog.text("close"),
            enabled: true,
        });
        View {
            inspection: None,
            layout: self.layout,
            title: self.catalog.text("project-title"),
            controls,
            message: self.catalog.resolve(&self.message).text,
            progress: self.pending.as_ref().map(|p| p.progress),
            confirmation: self.confirmation.as_ref().map(|decision| match decision {
                Decision::Save(_) => Confirmation {
                    title: self.catalog.text("confirm-save"),
                    message: self.catalog.text("apply-settings"),
                    accept: self.catalog.text("confirm"),
                    dismiss: self.catalog.text("keep-editing"),
                },
                Decision::Close => Confirmation {
                    title: self.catalog.text("close-title"),
                    message: if self.pending.is_some() {
                        self.catalog.text("close-working")
                    } else {
                        self.catalog.text("close-dirty")
                    },
                    accept: self.catalog.text("discard-close"),
                    dismiss: self.catalog.text("keep-editing"),
                },
            }),
        }
    }
    fn validate(settings: &Settings) -> Result<(), Message> {
        if settings.name.trim().is_empty() {
            Err(Message::new("name-required"))
        } else if settings.name.chars().count() > 80 {
            Err(Message::new("name-long"))
        } else if settings.description.chars().count() > 200 {
            Err(Message::new("description-long"))
        } else {
            Ok(())
        }
    }
    pub fn intent(&mut self, intent: Intent) {
        if self.closing {
            return;
        }
        if matches!(intent, Intent::RequestClose) {
            self.request_close();
            return;
        }
        // Modal ownership is authoritative, not just a renderer convention.
        if self.confirmation.is_some() {
            if let Intent::Confirm(yes) = intent {
                let decision = self.confirmation.take().expect("confirmation exists");
                match (decision, yes) {
                    (Decision::Save(settings), true) => {
                        if let Err(e) = self.command(Command::Save(settings)) {
                            self.message = e;
                        }
                    }
                    (Decision::Close, true) => {
                        self.pending = None;
                        self.closing = true;
                    }
                    (_, false) => self.message = Message::new("dismissed"),
                }
            }
            return;
        }
        match intent {
            Intent::Edit("name", value) => self.draft.name = value,
            Intent::Edit("description", value) if self.extended => self.draft.description = value,
            Intent::Toggle("backups", value) => self.draft.backups = value,
            Intent::Select("profile", id) => match BuildProfile::parse(id) {
                Ok(profile) => self.draft.profile = profile,
                Err(error) => self.message = error,
            },
            Intent::Activate("save") if self.pending.is_none() => {
                match Self::validate(&self.draft) {
                    Ok(()) => self.confirmation = Some(Decision::Save(self.draft.clone())),
                    Err(e) => self.message = e,
                }
            }
            Intent::Activate("close") => self.request_close(),
            Intent::Activate("cancel") => {
                let _ = self.command(Command::Cancel);
            }
            _ => {}
        }
    }
    pub fn is_dirty(&self) -> bool {
        self.saved
            .as_ref()
            .map_or(self.draft != Settings::default(), |saved| {
                saved != &self.draft
            })
    }
    pub fn should_close(&self) -> bool {
        self.closing
    }
    fn request_close(&mut self) {
        if self.is_dirty() || self.pending.is_some() {
            self.confirmation = Some(Decision::Close);
        } else {
            self.confirmation = None;
            self.closing = true;
        }
    }

    /// Automation calls the same validated typed boundary. Invoking Save explicitly
    /// is its confirmation; interactive adapters first collect a confirmation intent.
    pub fn command(&mut self, command: Command) -> Result<(), Message> {
        if self.closing {
            return Err(Message::new("closing"));
        }
        match command {
            Command::Save(settings) => {
                Self::validate(&settings)?;
                if self.pending.is_some() {
                    return Err(Message::new("already-saving"));
                }
                let id = self.next_operation;
                let next_operation = id
                    .checked_add(1)
                    .ok_or(Message::new("identity-exhausted"))?;
                let executions = self
                    .executions
                    .checked_add(1)
                    .ok_or(Message::new("counter-exhausted"))?;
                self.next_operation = next_operation;
                self.executions = executions;
                self.pending = Some(Pending {
                    id,
                    settings,
                    progress: 0,
                });
                self.message = Message::new("saving");
            }
            Command::Cancel => {
                self.pending = None;
                self.message = Message::new("cancelled");
            }
        }
        Ok(())
    }
    pub fn operation_id(&self) -> Option<u64> {
        self.pending.as_ref().map(|p| p.id)
    }

    /// Accept only results for the current operation. Results never replace drafts.
    pub fn operation_event(&mut self, id: u64, event: OperationEvent) {
        let Some(pending) = self.pending.as_mut().filter(|p| p.id == id) else {
            return;
        };
        match event {
            OperationEvent::Progress(value) => {
                pending.progress = pending.progress.max(value.min(99));
            }
            OperationEvent::Completed => {
                self.saved = self.pending.take().map(|p| p.settings);
                self.message = Message::count("saved", self.executions);
            }
            OperationEvent::Failed => {
                self.pending = None;
                self.message = Message::new("save-failed");
            }
        }
    }

    /// Deterministic fake executor for model/harness scenarios.
    /// Runnable hosts use the worker; tests can inject arbitrary event ordering.
    pub fn tick(&mut self) {
        if let Some(pending) = &self.pending {
            let id = pending.id;
            let next = pending.progress.saturating_add(10);
            self.operation_event(
                id,
                if next >= 100 {
                    OperationEvent::Completed
                } else {
                    OperationEvent::Progress(next)
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn locale_changes_do_not_replay_or_replace_operation_state() {
        let mut p = Project::default();
        p.intent(Intent::Edit("name", "Captured".into()));
        p.intent(Intent::Activate("save"));
        p.set_locale(Locale::French);
        assert_eq!(p.view().confirmation.unwrap().accept, "Confirmer");
        p.intent(Intent::Confirm(true));
        let operation = p.operation_id();
        p.intent(Intent::Edit("name", "Newer".into()));
        p.set_locale(Locale::Expanded);
        assert_eq!(p.operation_id(), operation);
        for _ in 0..10 {
            p.tick();
        }
        let message = p.message.clone();
        p.set_locale(Locale::French);
        assert!(p.view().message.starts_with("Enregistré"));
        p.set_locale(Locale::English);
        assert_eq!(p.view().message, "Saved. Executions: 1");
        assert_eq!(p.message, message);
        assert_eq!(p.executions, 1);
        assert_eq!(p.saved.as_ref().unwrap().name, "Captured");
        assert_eq!(p.draft.name, "Newer");
    }

    #[test]
    fn invalid_confirmation_cancel_and_background_edit() {
        let mut p = Project::default();
        p.intent(Intent::Activate("save"));
        assert_eq!(p.executions, 0);
        assert!(p.message.to_string().contains("required"));
        p.intent(Intent::Edit("name", "Original".into()));
        p.intent(Intent::Activate("save"));
        p.intent(Intent::Confirm(false));
        assert_eq!(p.executions, 0);
        p.intent(Intent::Activate("save"));
        p.intent(Intent::Confirm(true));
        p.intent(Intent::Activate("save"));
        p.intent(Intent::Edit("name", "New draft".into()));
        for _ in 0..10 {
            p.tick();
        }
        assert_eq!(p.executions, 1);
        assert_eq!(p.saved.unwrap().name, "Original");
        assert_eq!(p.draft.name, "New draft");
    }
    #[test]
    fn automation_and_interactive_outcomes_match() {
        let mut interactive = Project {
            extended: true,
            ..Project::default()
        };
        interactive.intent(Intent::Edit("name", "Corpus".into()));
        interactive.intent(Intent::Edit("description", "Extra field".into()));
        interactive.intent(Intent::Toggle("backups", true));
        interactive.intent(Intent::Activate("save"));
        interactive.intent(Intent::Confirm(true));
        let mut automation = Project::default();
        automation
            .command(Command::Save(interactive.draft.clone()))
            .unwrap();
        for _ in 0..10 {
            interactive.tick();
            automation.tick();
        }
        assert_eq!(interactive.saved, automation.saved);
        assert_eq!(interactive.executions, 1);
    }
    #[test]
    fn duplicate_passes_do_not_duplicate_effects_but_new_frames_can() {
        use crate::model::IntentBatch;
        let mut batch = IntentBatch::default();
        assert!(batch.begin(1).is_empty());
        batch.push(Intent::Activate("save"));
        assert!(batch.begin(1).is_empty());
        batch.push(Intent::Activate("save"));
        assert_eq!(batch.begin(2), vec![Intent::Activate("save")]);
        batch.push(Intent::Activate("save"));
        assert_eq!(batch.begin(3), vec![Intent::Activate("save")]);
    }
    #[test]
    fn exhausted_counter_rejects_without_consuming_operation_identity() {
        let mut p = Project {
            executions: u32::MAX,
            ..Project::default()
        };
        assert!(
            p.command(Command::Save(Settings {
                profile: Default::default(),
                name: "Valid".into(),
                backups: false,
                description: String::new()
            }))
            .is_err()
        );
        assert_eq!(p.next_operation, 1);
        assert!(p.operation_id().is_none());
    }
    #[test]
    fn stale_results_failure_retry_and_progress_ordering() {
        let mut p = Project::default();
        let settings = Settings {
            profile: Default::default(),
            name: "First".into(),
            backups: false,
            description: String::new(),
        };
        p.command(Command::Save(settings.clone())).unwrap();
        let first = p.operation_id().unwrap();
        p.operation_event(first, OperationEvent::Progress(70));
        p.operation_event(first, OperationEvent::Progress(20));
        assert_eq!(p.view().progress, Some(70));
        p.command(Command::Cancel).unwrap();
        p.command(Command::Save(settings.clone())).unwrap();
        let second = p.operation_id().unwrap();
        assert_ne!(first, second);
        p.operation_event(first, OperationEvent::Completed);
        p.operation_event(first, OperationEvent::Failed);
        assert!(p.saved.is_none());
        assert_eq!(p.operation_id(), Some(second));
        p.intent(Intent::Edit("name", "New draft".into()));
        p.operation_event(second, OperationEvent::Failed);
        assert!(p.operation_id().is_none());
        assert_eq!(p.draft.name, "New draft");
        p.command(Command::Save(settings)).unwrap();
        let third = p.operation_id().unwrap();
        p.operation_event(second, OperationEvent::Completed);
        p.operation_event(third, OperationEvent::Completed);
        p.operation_event(third, OperationEvent::Failed);
        assert_eq!(p.saved.unwrap().name, "First");
        assert_eq!(p.draft.name, "New draft");
    }

    #[test]
    fn close_preserves_on_dismiss_and_rejects_late_work_after_confirm() {
        let mut p = Project::default();
        p.intent(Intent::Edit("name", "Draft".into()));
        p.command(Command::Save(p.draft.clone())).unwrap();
        let id = p.operation_id().unwrap();
        p.intent(Intent::RequestClose);
        p.intent(Intent::Confirm(false));
        assert!(!p.should_close());
        assert_eq!(p.operation_id(), Some(id));
        assert_eq!(p.draft.name, "Draft");
        p.intent(Intent::RequestClose);
        p.intent(Intent::Confirm(true));
        assert!(p.should_close());
        assert!(p.operation_id().is_none());
        p.operation_event(id, OperationEvent::Completed);
        assert!(p.saved.is_none());
        assert!(p.command(Command::Save(p.draft.clone())).is_err());
    }
    #[test]
    fn clean_close_and_newer_draft_after_save_have_different_policies() {
        let mut pristine = Project::default();
        pristine.intent(Intent::RequestClose);
        assert!(pristine.should_close());
        let mut p = Project::default();
        p.intent(Intent::Edit("name", "Saved".into()));
        p.command(Command::Save(p.draft.clone())).unwrap();
        for _ in 0..10 {
            p.tick();
        }
        assert!(!p.is_dirty());
        p.intent(Intent::Edit("name", "New draft".into()));
        p.intent(Intent::RequestClose);
        assert!(!p.should_close());
        assert!(p.view().confirmation.is_some());
        p.intent(Intent::Confirm(false));
        p.intent(Intent::Edit("name", "Saved".into()));
        p.intent(Intent::RequestClose);
        assert!(p.should_close());
    }

    #[test]
    fn invalid_list_item_cannot_change_typed_profile() {
        let mut p = Project::default();
        p.intent(Intent::Select("profile", "release"));
        p.intent(Intent::Select("profile", "unknown"));
        assert_eq!(p.draft.profile, BuildProfile::Release);
        assert!(p.message.to_string().contains("Unknown build profile"));
    }
    #[test]
    fn cancellation_prevents_completion() {
        let mut p = Project::default();
        p.command(Command::Save(Settings {
            profile: Default::default(),
            name: "A".into(),
            backups: false,
            description: String::new(),
        }))
        .unwrap();
        p.tick();
        p.command(Command::Cancel).unwrap();
        for _ in 0..20 {
            p.tick();
        }
        assert!(p.saved.is_none());
    }
}
