//! Corpus message contract with Fluent and string-resource adapters. No renderer types.
use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use std::fmt;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CatalogFormat {
    #[default]
    Fluent,
    Resx,
    Xml,
}
impl CatalogFormat {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "fluent" => Ok(Self::Fluent),
            "resx" => Ok(Self::Resx),
            "xml" => Ok(Self::Xml),
            _ => Err("catalog format must be fluent, resx, or xml".into()),
        }
    }
}
enum CatalogData {
    Fluent {
        en: Box<FluentBundle<FluentResource>>,
        fr: Box<FluentBundle<FluentResource>>,
    },
    Strings {
        en: crate::resource_formats::StringCatalog,
        fr: crate::resource_formats::StringCatalog,
    },
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Locale {
    #[default]
    English,
    French,
    Expanded,
}
impl Locale {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value.to_ascii_lowercase().as_str() {
            "en" | "en-us" | "en-gb" => Ok(Self::English),
            "fr" | "fr-fr" | "fr-ca" => Ok(Self::French),
            "qps-ploc" => Ok(Self::Expanded),
            _ => Err(format!(
                "Unsupported locale {value}; use en, fr, or qps-ploc"
            )),
        }
    }
    pub fn next(self) -> Self {
        match self {
            Self::English => Self::French,
            Self::French => Self::Expanded,
            Self::Expanded => Self::English,
        }
    }
}
/// Message identity survives locale changes. The initial typed argument vocabulary
/// is an optional numeric count; arbitrary string interpolation is not implemented.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub id: &'static str,
    pub count: Option<u32>,
}
impl Message {
    pub fn new(id: &'static str) -> Self {
        Self { id, count: None }
    }
    pub fn count(id: &'static str, count: u32) -> Self {
        Self {
            id,
            count: Some(count),
        }
    }
}
impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&Catalog::default().resolve(self).text)
    }
}
#[derive(Debug)]
pub struct Resolution {
    pub text: String,
    pub diagnostics: Vec<String>,
}
pub struct Catalog {
    data: CatalogData,
    locale: Locale,
}
fn bundle(locale: &str, source: &str) -> Result<FluentBundle<FluentResource>, String> {
    if source.len() > 65536 {
        return Err("catalog exceeds 64 KiB".into());
    }
    let resource = FluentResource::try_new(source.into()).map_err(|(_, errors)| {
        let error = &errors[0];
        let prefix = source.get(..error.pos.start).unwrap_or(source);
        let line = prefix.bytes().filter(|b| *b == b'\n').count() + 1;
        let column = prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1;
        format!("{locale}.ftl:{line}:{column}: {}", error.kind)
    })?;
    let mut bundle = FluentBundle::new(vec![locale.parse().map_err(|e| format!("{e}"))?]);
    // Initial contract interpolates numeric counts only. No user text is injected.
    bundle.set_use_isolating(false);
    bundle.add_resource(resource).map_err(|errors| {
        format!(
            "{locale}.ftl: {}",
            errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        )
    })?;
    Ok(bundle)
}
impl Default for Catalog {
    fn default() -> Self {
        Self::from_sources(
            include_str!("../locales/en.ftl"),
            include_str!("../locales/fr.ftl"),
        )
        .expect("valid bundled catalogs")
    }
}
impl Catalog {
    pub fn from_sources(en: &str, fr: &str) -> Result<Self, String> {
        Ok(Self {
            data: CatalogData::Fluent {
                en: Box::new(bundle("en", en)?),
                fr: Box::new(bundle("fr", fr)?),
            },
            locale: Locale::English,
        })
    }
    pub fn translator_comment(&self, id: &str) -> Option<&str> {
        let CatalogData::Strings { en, fr } = &self.data else {
            return None;
        };
        let entry = if self.locale == Locale::French {
            fr.get(id).or_else(|| en.get(id))
        } else {
            en.get(id)
        };
        entry.and_then(|entry| entry.comment.as_deref())
    }
    pub fn locale(&self) -> Locale {
        self.locale
    }
    pub fn set_locale(&mut self, locale: Locale) {
        self.locale = locale;
    }
    pub fn text(&self, id: &'static str) -> String {
        self.resolve(&Message::new(id)).text
    }
    pub fn resolve(&self, message: &Message) -> Resolution {
        let mut diagnostics = Vec::new();
        let needs_count = matches!(message.id, "saved" | "operation-count");
        if needs_count != message.count.is_some() {
            return Resolution {
                text: format!("[{}]", message.id),
                diagnostics: vec![format!("{}: invalid count argument", message.id)],
            };
        }
        if let CatalogData::Strings { en, fr } = &self.data {
            let entry = if self.locale == Locale::French {
                fr.get(message.id).or_else(|| {
                    diagnostics.push(format!("fr: missing message {}", message.id));
                    en.get(message.id)
                })
            } else {
                en.get(message.id)
            };
            return match entry {
                Some(entry) => Resolution {
                    text: expanded(entry.render(message.count), self.locale),
                    diagnostics,
                },
                None => {
                    diagnostics.push(format!("en: missing message {}", message.id));
                    Resolution {
                        text: format!("[{}]", message.id),
                        diagnostics,
                    }
                }
            };
        }
        let CatalogData::Fluent { en, fr } = &self.data else {
            unreachable!()
        };
        let mut args = FluentArgs::new();
        if let Some(count) = message.count {
            args.set("count", count);
        }
        let candidates = if self.locale == Locale::French {
            vec![("fr", fr), ("en", en)]
        } else {
            vec![("en", en)]
        };
        for (locale, bundle) in candidates {
            let Some(pattern) = bundle.get_message(message.id).and_then(|m| m.value()) else {
                diagnostics.push(format!("{locale}: missing message {}", message.id));
                continue;
            };
            let mut errors = Vec::new();
            let mut text = bundle
                .format_pattern(pattern, Some(&args), &mut errors)
                .into_owned();
            if !errors.is_empty() {
                diagnostics.push(format!("{locale}: {}: {errors:?}", message.id));
                continue;
            }
            if self.locale == Locale::Expanded {
                let padding = "~".repeat(text.chars().count() / 3 + 4);
                text = format!("[{} {padding}]", text.replace('a', "á").replace('e', "ë"));
            }
            return Resolution { text, diagnostics };
        }
        Resolution {
            text: format!("[{}]", message.id),
            diagnostics,
        }
    }
}

/// External files are an all-or-nothing catalog pair, not an override cascade.
/// Each selected format has its own bounded, validated subset.
#[derive(Default)]
pub struct CatalogFiles {
    pub format: CatalogFormat,
    pub directory: Option<std::path::PathBuf>,
    pub diagnostic: Option<String>,
}
impl CatalogFiles {
    pub fn reload(&mut self) -> Option<Catalog> {
        let directory = self.directory.as_ref()?;
        match load_directory_format(directory, self.format) {
            Ok((catalog, warnings)) => {
                self.diagnostic = (!warnings.is_empty()).then(|| warnings.join("; "));
                Some(catalog)
            }
            Err(error) => {
                self.diagnostic = Some(error);
                None
            }
        }
    }
}
fn read_catalog(path: &std::path::Path) -> Result<String, String> {
    use std::io::Read;
    let mut source = String::new();
    std::fs::File::open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?
        .take(65537)
        .read_to_string(&mut source)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if source.len() > 65536 {
        return Err(format!("{}: catalog exceeds 64 KiB", path.display()));
    }
    Ok(source)
}
pub fn load_directory(directory: &std::path::Path) -> Result<(Catalog, Vec<String>), String> {
    load_directory_format(directory, CatalogFormat::Fluent)
}
pub fn load_directory_format(
    directory: &std::path::Path,
    format: CatalogFormat,
) -> Result<(Catalog, Vec<String>), String> {
    let (en, fr) = match format {
        CatalogFormat::Fluent => ("en.ftl", "fr.ftl"),
        CatalogFormat::Resx => ("Strings.resx", "Strings.fr.resx"),
        CatalogFormat::Xml => ("en.xml", "fr.xml"),
    };
    let en = read_catalog(&directory.join(en))?;
    let fr = read_catalog(&directory.join(fr))?;
    let result = if format == CatalogFormat::Fluent {
        validated_sources(&en, &fr)
    } else {
        validated_resources(&en, &fr, format)
    };
    result.map_err(|e| format!("{}: {e}", directory.display()))
}
fn expanded(text: String, locale: Locale) -> String {
    if locale != Locale::Expanded {
        return text;
    }
    let padding = "~".repeat(text.chars().count() / 3 + 4);
    format!("[{} {padding}]", text.replace('a', "á").replace('e', "ë"))
}
pub fn validated_resources(
    en: &str,
    fr: &str,
    format: CatalogFormat,
) -> Result<(Catalog, Vec<String>), String> {
    if format == CatalogFormat::Fluent {
        return validated_sources(en, fr);
    }
    let en = crate::resource_formats::parse(en, "en", format).map_err(|e| format!("en: {e}"))?;
    let fr = crate::resource_formats::parse(fr, "fr", format).map_err(|e| format!("fr: {e}"))?;
    let contract =
        FluentResource::try_new(include_str!("../locales/en.ftl").into()).expect("bundled syntax");
    let required: Vec<_> = contract
        .entries()
        .filter_map(|entry| match entry {
            fluent_syntax::ast::Entry::Message(m) => Some(m.id.name),
            _ => None,
        })
        .collect();
    let mut warnings = Vec::new();
    for (locale, entries) in [("en", &en), ("fr", &fr)] {
        for id in entries.keys() {
            if !required.contains(&id.as_str()) {
                return Err(format!("{locale}: unknown message {id}"));
            }
        }
        for id in &required {
            if !entries.contains_key(*id) {
                if locale == "en" {
                    return Err(format!("en: missing message {id}"));
                }
                warnings.push(format!("fr: missing message {id}; using English"));
            }
        }
    }
    Ok((
        Catalog {
            data: CatalogData::Strings { en, fr },
            locale: Locale::English,
        },
        warnings,
    ))
}

fn validate_pattern(
    pattern: &fluent_syntax::ast::Pattern<&str>,
    count: bool,
    depth: usize,
) -> Result<(), String> {
    use fluent_syntax::ast::PatternElement;
    if depth > 16 {
        return Err("message nesting exceeds 16 levels".into());
    }
    for element in &pattern.elements {
        if let PatternElement::Placeable { expression } = element {
            validate_expression(expression, count, depth + 1)?;
        }
    }
    Ok(())
}
fn validate_inline(
    inline: &fluent_syntax::ast::InlineExpression<&str>,
    count: bool,
    depth: usize,
) -> Result<(), String> {
    use fluent_syntax::ast::InlineExpression;
    if depth > 16 {
        return Err("message nesting exceeds 16 levels".into());
    }
    match inline {
        InlineExpression::StringLiteral { .. } | InlineExpression::NumberLiteral { .. } => Ok(()),
        InlineExpression::VariableReference { id } if count && id.name == "count" => Ok(()),
        InlineExpression::VariableReference { id } => {
            Err(format!("undeclared argument ${}", id.name))
        }
        InlineExpression::Placeable { expression } => {
            validate_expression(expression, count, depth + 1)
        }
        _ => Err(
            "references, terms and functions are not supported by the external-catalog proof"
                .into(),
        ),
    }
}
fn validate_expression(
    expression: &fluent_syntax::ast::Expression<&str>,
    count: bool,
    depth: usize,
) -> Result<(), String> {
    use fluent_syntax::ast::Expression;
    if depth > 16 {
        return Err("message nesting exceeds 16 levels".into());
    }
    match expression {
        Expression::Inline(inline) => validate_inline(inline, count, depth + 1),
        Expression::Select { selector, variants } => {
            validate_inline(selector, count, depth + 1)?;
            for variant in variants {
                validate_pattern(&variant.value, count, depth + 1)?;
            }
            Ok(())
        }
    }
}
/// Validate every branch's argument references, not just the currently rendered
/// plural category. The bundled English resource declares the corpus message set.
pub fn validated_sources(en: &str, fr: &str) -> Result<(Catalog, Vec<String>), String> {
    use fluent_syntax::ast::Entry;
    let contract =
        FluentResource::try_new(include_str!("../locales/en.ftl").into()).expect("bundled syntax");
    let required: Vec<_> = contract
        .entries()
        .filter_map(|entry| match entry {
            Entry::Message(m) => Some(m.id.name),
            _ => None,
        })
        .collect();
    let candidate = Catalog::from_sources(en, fr)?;
    let mut warnings = Vec::new();
    let CatalogData::Fluent {
        en: en_bundle,
        fr: fr_bundle,
    } = &candidate.data
    else {
        unreachable!()
    };
    for (locale, source, bundle) in [("en.ftl", en, en_bundle), ("fr.ftl", fr, fr_bundle)] {
        let resource =
            FluentResource::try_new(source.into()).map_err(|(_, e)| format!("{locale}: {e:?}"))?;
        for entry in resource.entries() {
            match entry {
                Entry::Message(message) => {
                    let id = message.id.name;
                    if !required.contains(&id) {
                        return Err(format!("{locale}: unknown message {id}"));
                    }
                    if !message.attributes.is_empty() {
                        return Err(format!("{locale}: {id}: attributes are not supported"));
                    }
                    let pattern = message
                        .value
                        .as_ref()
                        .ok_or_else(|| format!("{locale}: {id}: missing value"))?;
                    validate_pattern(pattern, matches!(id, "saved" | "operation-count"), 0)
                        .map_err(|e| format!("{locale}: {id}: {e}"))?;
                    // Empty rendered translations cannot hide a control label.
                    let message = bundle.get_message(id).expect("parsed message");
                    for count in [0u32, 1, 2, u32::MAX] {
                        let mut args = FluentArgs::new();
                        if matches!(id, "saved" | "operation-count") {
                            args.set("count", count);
                        }
                        let mut errors = Vec::new();
                        let text = bundle.format_pattern(
                            message.value().unwrap(),
                            Some(&args),
                            &mut errors,
                        );
                        if !errors.is_empty() || text.trim().is_empty() {
                            return Err(format!(
                                "{locale}: {id}: empty or unformattable value ({errors:?})"
                            ));
                        }
                    }
                }
                Entry::Comment(_) | Entry::GroupComment(_) | Entry::ResourceComment(_) => {}
                _ => {
                    return Err(format!(
                        "{locale}: only messages and comments are supported"
                    ));
                }
            }
        }
        let missing: Vec<_> = required
            .iter()
            .filter(|id| bundle.get_message(id).is_none())
            .collect();
        if !missing.is_empty() {
            if locale == "en.ftl" {
                return Err(format!("en.ftl: missing required messages: {missing:?}"));
            }
            warnings.push(format!(
                "fr.ftl: {} messages fall back to English",
                missing.len()
            ));
        }
    }
    Ok((candidate, warnings))
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Files(std::path::PathBuf);
    impl Files {
        fn new() -> Self {
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let dir = std::env::temp_dir().join(format!(
                "rustlibrary-catalog-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
            std::fs::create_dir(&dir).unwrap();
            std::fs::write(dir.join("en.ftl"), include_str!("../locales/en.ftl")).unwrap();
            std::fs::write(dir.join("fr.ftl"), include_str!("../locales/fr.ftl")).unwrap();
            Self(dir)
        }
    }
    impl Drop for Files {
        fn drop(&mut self) {
            for name in ["en.ftl", "fr.ftl"] {
                let _ = std::fs::remove_file(self.0.join(name));
            }
            let _ = std::fs::remove_dir(&self.0);
        }
    }
    #[test]
    fn external_contract_validates_all_branches_and_fallback() {
        let en = include_str!("../locales/en.ftl");
        let (mut catalog, warnings) = validated_sources(en, "save = Sauver").unwrap();
        assert_eq!(warnings.len(), 1);
        catalog.set_locale(Locale::French);
        assert_eq!(catalog.text("save"), "Sauver");
        assert_eq!(catalog.text("close"), "Close");
        assert!(validated_sources("save = Save", "").is_err());
        for bad in [
            "saved = { $count ->\n [3] { $undeclared }\n *[other] OK\n}",
            "save = { close }",
            "save = { NUMBER(2) }",
            "-term = Term",
            "save = Save\n .title = Title",
            "save = { \" \" }",
            "unknown = Unknown",
        ] {
            assert!(validated_sources(en, bad).is_err(), "{bad}");
        }
    }
    #[test]
    fn file_reload_is_atomic_preserves_work_and_recovers_after_io_errors() {
        use crate::model::Intent;
        use crate::project::{Command, OperationEvent, Project};
        let files = Files::new();
        let mut loader = CatalogFiles {
            directory: Some(files.0.clone()),
            format: CatalogFormat::Fluent,
            diagnostic: None,
        };
        let mut project = Project::default();
        project.set_locale(Locale::French);
        project.intent(Intent::Edit("name", "Captured".into()));
        project
            .command(Command::Save(project.draft.clone()))
            .unwrap();
        let operation = project.operation_id().unwrap();
        project.intent(Intent::Edit("name", "Newer draft".into()));
        project.install_catalog(loader.reload().unwrap());
        let old_title = project.view().title;
        // A valid changed English file must not leak out of an invalid pair.
        let changed_en =
            include_str!("../locales/en.ftl").replace("Project Configuration", "Changed heading");
        std::fs::write(files.0.join("en.ftl"), changed_en).unwrap();
        for bytes in [b"save = {".as_slice(), &[0xff], &vec![b'a'; 65537]] {
            std::fs::write(files.0.join("fr.ftl"), bytes).unwrap();
            assert!(loader.reload().is_none());
            assert!(loader.diagnostic.is_some());
            assert_eq!(project.view().title, old_title);
            assert_eq!(project.operation_id(), Some(operation));
        }
        std::fs::remove_file(files.0.join("fr.ftl")).unwrap();
        assert!(loader.reload().is_none());
        project.set_locale(Locale::English);
        assert_eq!(project.view().title, "Project Configuration");
        std::fs::write(files.0.join("fr.ftl"), include_str!("../locales/fr.ftl")).unwrap();
        project.install_catalog(loader.reload().unwrap());
        assert!(loader.diagnostic.is_none());
        assert_eq!(project.view().title, "Changed heading");
        project.operation_event(operation, OperationEvent::Completed);
        assert_eq!(project.executions, 1);
        assert_eq!(project.draft.name, "Newer draft");
        assert_eq!(project.saved.as_ref().unwrap().name, "Captured");
        project.install_catalog(Catalog::default());
        assert_eq!(project.locale(), Locale::English);
        assert_eq!(project.view().title, "Project Configuration");
        assert_eq!(project.executions, 1);
    }

    #[test]
    fn fallback_missing_arguments_and_duplicates_are_explicit() {
        let mut catalog =
            Catalog::from_sources("hello = Hello\nsaved = Saved { $count }", "other = Autre")
                .unwrap();
        catalog.set_locale(Locale::French);
        let result = catalog.resolve(&Message::new("hello"));
        assert_eq!(result.text, "Hello");
        assert_eq!(result.diagnostics.len(), 1);
        assert_eq!(catalog.resolve(&Message::new("missing")).text, "[missing]");
        assert!(
            !catalog
                .resolve(&Message::new("saved"))
                .diagnostics
                .is_empty()
        );
        assert_eq!(catalog.resolve(&Message::count("saved", 2)).text, "Saved 2");
        assert!(Catalog::from_sources("same = One\nsame = Two", "").is_err());
        assert!(Catalog::from_sources("bad = {", "").is_err());
        let mut bad_format =
            Catalog::from_sources("hello = Hello", "hello = { $unknown }").unwrap();
        bad_format.set_locale(Locale::French);
        assert_eq!(bad_format.resolve(&Message::new("hello")).text, "Hello");
    }
    #[test]
    fn plurals_and_expansion_preserve_message_identity() {
        let mut catalog = Catalog::default();
        assert_eq!(
            catalog.resolve(&Message::count("operation-count", 1)).text,
            "One operation"
        );
        catalog.set_locale(Locale::French);
        assert_eq!(
            catalog.resolve(&Message::count("operation-count", 2)).text,
            "2 opérations"
        );
        catalog.set_locale(Locale::Expanded);
        assert!(catalog.text("save").len() > "Save".len());
    }
}
