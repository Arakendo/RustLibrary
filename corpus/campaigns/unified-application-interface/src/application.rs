//! Host routing for the corpus consumers; no renderer-specific definitions.
use crate::{
    localization::{Catalog, Locale},
    model::{Intent, View},
    project::Project,
    specimen::Specimen,
    worker::Worker,
};
pub enum Application {
    Browser(Box<dyn crate::browser::Browser>, Locale),
    Project(Box<Project>),
    Specimen(Box<Specimen>),
}
impl Application {
    pub fn interactive(
        extended: bool,
        specimen: bool,
        fixture: Option<crate::browser::Fixture>,
    ) -> Self {
        if let Some(fixture) = fixture {
            Self::Browser(fixture.build(), Locale::English)
        } else {
            Self::new(extended, specimen)
        }
    }
    pub fn new(extended: bool, specimen: bool) -> Self {
        if specimen {
            Self::Specimen(Box::default())
        } else {
            Self::Project(Box::new(Project::new(extended)))
        }
    }
    pub fn view(&self) -> View {
        match self {
            Self::Project(p) => p.view(),
            Self::Specimen(s) => s.view(),
            Self::Browser(s, _) => s.view(),
        }
    }
    pub fn intent(&mut self, intent: Intent) {
        match self {
            Self::Project(p) => p.intent(intent),
            Self::Specimen(s) => s.intent(intent),
            Self::Browser(s, _) => s.intent(intent),
        }
    }
    /// Resolve a desktop copy request against current consumer permissions.
    pub fn copy_value(&mut self, id: crate::model::Id) -> Option<String> {
        match self {
            Self::Browser(app, _) => app.copy_value(id),
            _ => None,
        }
    }
    pub fn locale(&self) -> Locale {
        match self {
            Self::Project(p) => p.locale(),
            Self::Specimen(s) => s.locale(),
            Self::Browser(_, active) => *active,
        }
    }
    pub fn set_locale(&mut self, locale: Locale) {
        match self {
            Self::Project(p) => p.set_locale(locale),
            Self::Specimen(s) => s.set_locale(locale),
            Self::Browser(_, active) => *active = locale,
        }
    }
    pub fn install_catalog(&mut self, catalog: Catalog) {
        match self {
            Self::Project(p) => p.install_catalog(catalog),
            Self::Specimen(s) => s.install_catalog(catalog),
            Self::Browser(_, _) => {}
        }
    }
    pub fn should_close(&self) -> bool {
        match self {
            Self::Project(p) => p.should_close(),
            Self::Specimen(s) => s.should_close(),
            Self::Browser(s, _) => s.closed(),
        }
    }
    pub fn pump(&mut self, worker: &mut Worker) {
        if let Self::Project(p) = self {
            worker.pump(p);
        }
    }
}
