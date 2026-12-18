pub use rustlibrary_ui::theme::*;
use std::path::PathBuf;

/// Common presentation-host arguments; automation keeps its separate contract.
#[derive(Debug, Default, PartialEq)]
pub struct HostOptions {
    pub extended: bool,
    pub specimen: bool,
    pub fixture: Option<crate::browser::Fixture>,
    pub theme_path: Option<PathBuf>,
    pub locale: crate::localization::Locale,
    pub catalog_format: crate::localization::CatalogFormat,
    pub catalog_dir: Option<PathBuf>,
}
pub fn host_args(args: impl IntoIterator<Item = String>) -> Result<HostOptions, String> {
    let mut args = args.into_iter();
    let mut extended = false;
    let mut specimen = false;
    let mut fixture = None;
    let mut locale = crate::localization::Locale::default();
    let mut path = None;
    let mut catalog_dir = None;
    let mut catalog_format = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--extended" => extended = true,
            "--specimen" => specimen = true,
            flag if crate::browser::Fixture::flag(flag).is_some() => {
                if fixture.is_some() {
                    return Err("Choose one inspection fixture".into());
                }
                fixture = crate::browser::Fixture::flag(flag);
            }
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
    if fixture.is_some() && (specimen || extended) {
        return Err("Inspection fixtures cannot be combined with --specimen or --extended".into());
    }
    Ok(HostOptions {
        fixture,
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
