//! Deterministic living style guide, authored only with the shared vocabulary.
use crate::{
    localization::{Catalog, Locale, Message},
    model::*,
};

pub struct Specimen {
    catalog: Catalog,
    pub text: String,
    pub checked: bool,
    pub scenario: Id,
    pub compact: bool,
    pub fill: bool,
    pub accepted: u32,
    confirmation: bool,
    closing: bool,
    message: Message,
}
impl Default for Specimen {
    fn default() -> Self {
        Self {
            catalog: Catalog::default(),
            text: String::new(),
            checked: false,
            scenario: "normal",
            compact: false,
            fill: false,
            accepted: 0,
            confirmation: false,
            closing: false,
            message: Message::new("name-hint"),
        }
    }
}
impl Specimen {
    pub fn locale(&self) -> Locale {
        self.catalog.locale()
    }
    pub fn set_locale(&mut self, locale: Locale) {
        self.catalog.set_locale(locale);
    }
    pub fn install_catalog(&mut self, mut catalog: Catalog) {
        catalog.set_locale(self.locale());
        self.catalog = catalog;
    }
    pub fn should_close(&self) -> bool {
        self.closing
    }
    pub fn intent(&mut self, intent: Intent) {
        if self.closing {
            return;
        }
        if self.confirmation {
            match intent {
                Intent::Confirm(yes) => {
                    self.confirmation = false;
                    if yes {
                        self.accepted = self.accepted.saturating_add(1);
                        self.message = Message::count("saved", self.accepted);
                    } else {
                        self.message = Message::new("dismissed");
                    }
                }
                Intent::RequestClose => self.confirmation = false,
                _ => {}
            }
            return;
        }
        match intent {
            Intent::Edit("sample-text", value) => self.text = value,
            Intent::Toggle("sample-toggle", value) => self.checked = value,
            Intent::Toggle("compact", value) => self.compact = value,
            Intent::Toggle("fill", value) => self.fill = value,
            Intent::Select("scenario", value)
                if matches!(
                    value,
                    "normal" | "validation" | "progress" | "disabled" | "long"
                ) =>
            {
                self.scenario = value;
                self.message = Message::new(match value {
                    "validation" => "name-required",
                    "progress" => "saving",
                    _ => "name-hint",
                });
            }
            Intent::Activate("sample-confirm")
                if self.scenario != "disabled" && self.scenario != "progress" =>
            {
                self.confirmation = true
            }
            Intent::Activate("sample-cancel") if self.scenario == "progress" => {
                self.scenario = "normal";
                self.message = Message::new("cancelled");
            }
            Intent::RequestClose | Intent::Activate("close") => self.closing = true,
            _ => {}
        }
    }
    pub fn view(&self) -> View {
        let text = |id| self.catalog.text(id);
        let mut label = text("project-name");
        if self.scenario == "long" {
            label = format!("{label} — {}", text("close-working").repeat(3));
        }
        View {
            inspection: None,
            title: format!("UI Style Guide — {}", text("project-title")),
            layout: LayoutHints {
                density: if self.compact {
                    Density::Compact
                } else {
                    Density::Comfortable
                },
                width: if self.fill {
                    FormWidth::Fill
                } else {
                    FormWidth::Reading
                },
                ..Default::default()
            },
            controls: vec![
                Control::Toggle {
                    id: "compact",
                    label: "Specimen: compact density".into(),
                    value: self.compact,
                },
                Control::Toggle {
                    id: "fill",
                    label: "Specimen: fill available width".into(),
                    value: self.fill,
                },
                Control::List {
                    id: "scenario",
                    label: "Specimen state (deterministic)".into(),
                    items: [
                        ("normal", "Normal"),
                        ("validation", "Validation message"),
                        ("progress", "Progress at 45%"),
                        ("disabled", "Disabled action"),
                        ("long", "Long label"),
                    ]
                    .into_iter()
                    .map(|(id, label)| ListItem {
                        id,
                        label: label.into(),
                    })
                    .collect(),
                    selected: Some(self.scenario),
                },
                Control::Text {
                    id: "sample-text",
                    label,
                    value: self.text.clone(),
                },
                Control::Toggle {
                    id: "sample-toggle",
                    label: text("backups"),
                    value: self.checked,
                },
                Control::Action {
                    id: "sample-confirm",
                    label: text("confirm-save"),
                    enabled: !matches!(self.scenario, "disabled" | "progress"),
                },
                Control::Action {
                    id: "sample-cancel",
                    label: text("cancel"),
                    enabled: self.scenario == "progress",
                },
                Control::Action {
                    id: "close",
                    label: text("close"),
                    enabled: true,
                },
            ],
            message: self.catalog.resolve(&self.message).text,
            progress: (self.scenario == "progress").then_some(45),
            confirmation: self.confirmation.then(|| Confirmation {
                title: text("confirm-save"),
                message: text("apply-settings"),
                accept: text("confirm"),
                dismiss: text("keep-editing"),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn specimen_transitions_preserve_draft_and_enforce_modal_and_disabled_states() {
        let mut specimen = Specimen::default();
        specimen.intent(Intent::Edit("sample-text", "Draft".into()));
        specimen.intent(Intent::Select("scenario", "disabled"));
        specimen.intent(Intent::Activate("sample-confirm"));
        assert!(specimen.view().confirmation.is_none());
        specimen.intent(Intent::Select("scenario", "progress"));
        assert_eq!(specimen.view().progress, Some(45));
        specimen.intent(Intent::Activate("sample-cancel"));
        assert_eq!(specimen.view().progress, None);
        specimen.intent(Intent::Activate("sample-confirm"));
        specimen.intent(Intent::Edit("sample-text", "Blocked".into()));
        specimen.intent(Intent::Confirm(true));
        specimen.intent(Intent::Confirm(true));
        assert_eq!(specimen.accepted, 1);
        specimen.set_locale(Locale::French);
        specimen.install_catalog(Catalog::default());
        assert_eq!(specimen.text, "Draft");
        assert_eq!(specimen.locale(), Locale::French);
        assert_eq!(specimen.accepted, 1);
        specimen.intent(Intent::Select("scenario", "invented"));
        assert_eq!(specimen.scenario, "normal");
    }
}
