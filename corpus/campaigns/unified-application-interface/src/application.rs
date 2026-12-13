//! Host routing for the two corpus consumers; no renderer-specific definitions.
use crate::{
    localization::{Catalog, Locale},
    model::{Intent, View},
    project::Project,
    specimen::Specimen,
    worker::Worker,
};
pub enum Application {
    Project(Box<Project>),
    Specimen(Box<Specimen>),
}
impl Application {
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
        }
    }
    pub fn intent(&mut self, intent: Intent) {
        match self {
            Self::Project(p) => p.intent(intent),
            Self::Specimen(s) => s.intent(intent),
        }
    }
    pub fn locale(&self) -> Locale {
        match self {
            Self::Project(p) => p.locale(),
            Self::Specimen(s) => s.locale(),
        }
    }
    pub fn set_locale(&mut self, locale: Locale) {
        match self {
            Self::Project(p) => p.set_locale(locale),
            Self::Specimen(s) => s.set_locale(locale),
        }
    }
    pub fn install_catalog(&mut self, catalog: Catalog) {
        match self {
            Self::Project(p) => p.install_catalog(catalog),
            Self::Specimen(s) => s.install_catalog(catalog),
        }
    }
    pub fn should_close(&self) -> bool {
        match self {
            Self::Project(p) => p.should_close(),
            Self::Specimen(s) => s.should_close(),
        }
    }
    pub fn pump(&mut self, worker: &mut Worker) {
        if let Self::Project(p) = self {
            worker.pump(p);
        }
    }
}
