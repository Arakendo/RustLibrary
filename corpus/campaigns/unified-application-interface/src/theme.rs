//! Incubating theme-file contract. No renderer or domain state is stored here.
use serde::Deserialize;
use std::{io::Read, path::PathBuf};

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    pub schema_version: u32,
    #[serde(default)]
    pub colors: Colors,
    #[serde(default)]
    pub desktop: Desktop,
    #[serde(default)]
    pub terminal: Terminal,
}
impl Default for Theme {
    fn default() -> Self {
        Self {
            schema_version: 1,
            colors: Colors::default(),
            desktop: Desktop::default(),
            terminal: Terminal::default(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Colors {
    pub background: String,
    pub surface: String,
    pub text: String,
    pub muted: String,
    pub accent: String,
    pub error: String,
    pub focus: String,
}
impl Default for Colors {
    fn default() -> Self {
        Self {
            background: "#181818".into(),
            surface: "#242424".into(),
            text: "#eeeeee".into(),
            muted: "#aaaaaa".into(),
            accent: "#168aad".into(),
            error: "#ef767a".into(),
            focus: "#85d7ff".into(),
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Desktop {
    pub dialog: Dialog,
    pub button: Button,
}
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Dialog {
    pub padding: Option<u8>,
    pub content_width: Option<f32>,
}
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Button {
    pub min_height: Option<f32>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Border {
    #[default]
    Plain,
    Rounded,
    Double,
}
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Terminal {
    pub border: Border,
}

pub fn rgb(value: &str) -> Result<[u8; 3], String> {
    let bytes = value.as_bytes();
    if bytes.len() != 7 || bytes[0] != b'#' || !bytes[1..].iter().all(u8::is_ascii_hexdigit) {
        return Err("expected #RRGGBB".into());
    }
    Ok([
        u8::from_str_radix(&value[1..3], 16).unwrap(),
        u8::from_str_radix(&value[3..5], 16).unwrap(),
        u8::from_str_radix(&value[5..7], 16).unwrap(),
    ])
}
impl Theme {
    pub fn parse(source: &str) -> Result<(Self, Vec<String>), String> {
        if source.len() > 65536 {
            return Err("theme exceeds 64 KiB".into());
        }
        let candidate: Self = toml::from_str(source).map_err(|e| format!("theme schema: {e}"))?;
        if candidate.schema_version != 1 {
            return Err("schema_version must be 1".into());
        }
        for (name, value) in [
            ("background", &candidate.colors.background),
            ("surface", &candidate.colors.surface),
            ("text", &candidate.colors.text),
            ("muted", &candidate.colors.muted),
            ("accent", &candidate.colors.accent),
            ("error", &candidate.colors.error),
            ("focus", &candidate.colors.focus),
        ] {
            rgb(value).map_err(|e| format!("colors.{name}: {e}"))?;
        }
        if let Some(padding) = candidate.desktop.dialog.padding {
            if !(8..=64).contains(&padding) {
                return Err("desktop.dialog.padding must be 8..64".into());
            }
        }
        for (name, value, min, max) in [
            (
                "desktop.dialog.content_width",
                candidate.desktop.dialog.content_width,
                160.0,
                960.0,
            ),
            (
                "desktop.button.min_height",
                candidate.desktop.button.min_height,
                24.0,
                80.0,
            ),
        ] {
            if let Some(value) = value {
                if !value.is_finite() || value < min || value > max {
                    return Err(format!("{name} must be finite and {min}..{max}"));
                }
            }
        }
        let mut warnings = Vec::new();
        // A deliberately limited usability check, not contrast certification.
        let text = rgb(&candidate.colors.text)?;
        for (name, value) in [
            ("background", &candidate.colors.background),
            ("surface", &candidate.colors.surface),
        ] {
            if text == rgb(value)? {
                warnings.push(format!("usability: text and {name} are identical"));
            }
        }
        Ok((candidate, warnings))
    }
}

/// Hosts explicitly reload on F5. Each load starts from defaults, so removing an
/// override really resets it. A failed candidate never modifies the active theme.
#[derive(Default)]
pub struct ThemeSession {
    pub active: Theme,
    pub diagnostic: Option<String>,
    path: Option<PathBuf>,
}
impl ThemeSession {
    pub fn new(path: Option<PathBuf>) -> Self {
        let mut session = Self {
            path,
            ..Self::default()
        };
        if session.path.is_some() {
            session.reload();
        }
        session
    }
    pub fn replace(&mut self, source: &str) -> bool {
        match Theme::parse(source) {
            Ok((theme, warnings)) => {
                self.active = theme;
                self.diagnostic = (!warnings.is_empty()).then(|| warnings.join("; "));
                true
            }
            Err(error) => {
                self.diagnostic = Some(error);
                false
            }
        }
    }
    pub fn reload(&mut self) {
        let Some(path) = self.path.clone() else {
            return;
        };
        let result = (|| -> Result<String, String> {
            let file = std::fs::File::open(&path).map_err(|e| e.to_string())?;
            let mut source = String::new();
            file.take(65537)
                .read_to_string(&mut source)
                .map_err(|e| e.to_string())?;
            Ok(source)
        })();
        match result {
            Ok(source) => {
                self.replace(&source);
            }
            Err(error) => self.diagnostic = Some(error),
        }
        if let Some(error) = &mut self.diagnostic {
            *error = format!("{}: {error}", path.display());
        }
    }
    pub fn reset(&mut self) {
        self.active = Theme::default();
        self.diagnostic = None;
    }
}

/// Common presentation-host arguments; automation keeps its separate contract.
#[derive(Debug, Default, PartialEq)]
pub struct HostOptions {
    pub extended: bool,
    pub specimen: bool,
    pub theme_path: Option<PathBuf>,
    pub locale: crate::localization::Locale,
    pub catalog_format: crate::localization::CatalogFormat,
    pub catalog_dir: Option<PathBuf>,
}
pub fn host_args(args: impl IntoIterator<Item = String>) -> Result<HostOptions, String> {
    let mut args = args.into_iter();
    let mut extended = false;
    let mut specimen = false;
    let mut locale = crate::localization::Locale::default();
    let mut path = None;
    let mut catalog_dir = None;
    let mut catalog_format = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--extended" => extended = true,
            "--specimen" => specimen = true,
            "--locale" => {
                locale = crate::localization::Locale::parse(
                    &args.next().ok_or("--locale needs a value")?,
                )?
            }
            "--catalog-format" => {
                if catalog_format.is_some() {
                    return Err("--catalog-format specified twice".into());
                }
                catalog_format = Some(crate::localization::CatalogFormat::parse(
                    &args.next().ok_or("--catalog-format needs a value")?,
                )?);
            }
            "--catalog-dir" => {
                if catalog_dir.is_some() {
                    return Err("--catalog-dir specified twice".into());
                }
                catalog_dir = Some(PathBuf::from(
                    args.next().ok_or("--catalog-dir needs a path")?,
                ));
            }
            "--theme" => {
                if path.is_some() {
                    return Err("--theme specified twice".into());
                }
                path = Some(PathBuf::from(args.next().ok_or("--theme needs a path")?));
            }
            _ => return Err(format!("Unknown argument: {arg}")),
        }
    }
    if catalog_format.is_some() && catalog_dir.is_none() {
        return Err("--catalog-format requires --catalog-dir".into());
    }
    Ok(HostOptions {
        extended,
        specimen,
        theme_path: path,
        locale,
        catalog_dir,
        catalog_format: catalog_format.unwrap_or_default(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_reload_is_atomic_and_removed_overrides_reset() {
        let mut session = ThemeSession::default();
        assert!(
            session.replace(
                "schema_version=1\n[colors]\naccent='#aabbcc'\n[desktop.dialog]\npadding=32"
            )
        );
        let saved = session.active.clone();
        for source in [
            "schema_version=2",
            "schema_version=1\nunknown=2",
            "schema_version=1\n[desktop.button]\nmin_height=nan",
            "schema_version=1\n[desktop.dialog]\npadding=0",
            "schema_version=1\n[colors]\ntext='ééé'",
            "schema_version=1\n[terminal]\nborder='other'",
            "[colors]\ntext='#112233'",
        ] {
            assert!(!session.replace(source), "{source}");
            assert_eq!(session.active, saved);
        }
        assert!(session.replace("schema_version=1"));
        assert_eq!(session.active, Theme::default());
    }
    #[test]
    fn usability_warning_is_distinct_from_schema_rejection() {
        let mut session = ThemeSession::default();
        assert!(session.replace("schema_version=1\n[colors]\ntext='#181818'"));
        assert!(session.diagnostic.as_ref().unwrap().contains("usability"));
        session.reset();
        assert!(session.diagnostic.is_none());
        assert_eq!(session.active, Theme::default());
        assert!(Theme::parse(&" ".repeat(65537)).is_err());
    }
    #[test]
    fn host_arguments_do_not_silently_ignore_mistakes() {
        assert!(host_args(["--theme".into()]).is_err());
        assert!(host_args(["--typo".into()]).is_err());
        assert_eq!(
            host_args(["--extended".into(), "--theme".into(), "x.toml".into()]).unwrap(),
            HostOptions {
                extended: true,
                theme_path: Some("x.toml".into()),
                ..HostOptions::default()
            }
        );
    }
}
