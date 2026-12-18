use rustlibrary_corpus_ui::project::{BuildProfile, Command, Project, Settings};
fn run() -> Result<(), String> {
    if let Some(fixture) = std::env::args()
        .nth(1)
        .as_deref()
        .and_then(rustlibrary_corpus_ui::browser::Fixture::flag)
    {
        let mut browser = fixture.build();
        let mut args = std::env::args().skip(2);
        let mut result = None;
        while let Some(verb) = args.next() {
            let key = args.next().ok_or("Expected a key")?;
            result = Some(browser.execute(&verb, &key)?);
        }
        println!("{}", result.ok_or("Expected a browser command")?);
        return Ok(());
    }
    let mut settings = Settings {
        profile: Default::default(),
        name: String::new(),
        backups: false,
        description: String::new(),
    };
    let mut catalog_dir = None;
    let mut catalog_format = None;
    let mut locale = rustlibrary_corpus_ui::localization::Locale::default();
    let mut profile = "development".to_owned();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--name" => settings.name = args.next().ok_or("--name needs a value")?,
            "--description" => {
                settings.description = args.next().ok_or("--description needs a value")?
            }
            "--backups" => settings.backups = true,
            "--profile" => profile = args.next().ok_or("--profile needs a value")?,
            "--catalog-format" => {
                if catalog_format.is_some() {
                    return Err("--catalog-format specified twice".into());
                }
                catalog_format = Some(rustlibrary_corpus_ui::localization::CatalogFormat::parse(
                    &args.next().ok_or("--catalog-format needs a value")?,
                )?);
            }
            "--catalog-dir" => {
                if catalog_dir.is_some() {
                    return Err("--catalog-dir specified twice".into());
                }
                catalog_dir = Some(std::path::PathBuf::from(
                    args.next().ok_or("--catalog-dir needs a path")?,
                ));
            }
            "--locale" => {
                locale = rustlibrary_corpus_ui::localization::Locale::parse(
                    &args.next().ok_or("--locale needs a value")?,
                )?
            }
            _ => {
                return Err(format!(
                    "Unknown argument {arg}. Usage: ui-automation --name NAME [--backups] [--description TEXT] [--profile development|release|test] [--locale en|fr|qps-ploc] [--catalog-dir PATH] [--catalog-format fluent|resx|xml]"
                ));
            }
        }
    }
    if catalog_format.is_some() && catalog_dir.is_none() {
        return Err("--catalog-format requires --catalog-dir".into());
    }
    let mut catalog = if let Some(directory) = catalog_dir {
        let (catalog, warnings) = rustlibrary_corpus_ui::localization::load_directory_format(
            &directory,
            catalog_format.unwrap_or_default(),
        )?;
        for warning in warnings {
            eprintln!("Catalog: {warning}");
        }
        catalog
    } else {
        rustlibrary_corpus_ui::localization::Catalog::default()
    };
    catalog.set_locale(locale);
    settings.profile =
        BuildProfile::parse(&profile).map_err(|error| catalog.resolve(&error).text)?;
    let mut project = Project::default();
    project.set_locale(locale);
    project.install_catalog(catalog);
    project
        .command(Command::Save(settings))
        .map_err(|error| project.localize(&error))?;
    let mut worker = rustlibrary_corpus_ui::worker::Worker::new(std::time::Duration::ZERO);
    while project.operation_id().is_some() {
        worker.pump(&mut project);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    if project.saved.is_none() {
        return Err(project.view().message);
    }
    println!(
        r#"{{"status":"saved","executions":{},"profile":"{}"}}"#,
        project.executions,
        project.saved.as_ref().unwrap().profile.id()
    );
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(2);
    }
}
