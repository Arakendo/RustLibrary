use rustlibrary_corpus_ui::localization::{
    Catalog, CatalogFiles, CatalogFormat, Locale, Message, load_directory_format,
    validated_resources,
};
use std::path::PathBuf;
fn samples(format: CatalogFormat) -> (&'static str, &'static str) {
    match format {
        CatalogFormat::Resx => (
            include_str!("../locales/resx/Strings.resx"),
            include_str!("../locales/resx/Strings.fr.resx"),
        ),
        _ => (
            include_str!("../locales/xml/en.xml"),
            include_str!("../locales/xml/fr.xml"),
        ),
    }
}
#[test]
fn string_formats_preserve_labels_arguments_comments_and_fallback() {
    for format in [CatalogFormat::Resx, CatalogFormat::Xml] {
        let (en, fr) = samples(format);
        let (mut catalog, warnings) = validated_resources(en, fr, format).unwrap();
        assert!(warnings.is_empty());
        for locale in [Locale::English, Locale::French, Locale::Expanded] {
            catalog.set_locale(locale);
            let mut fluent = Catalog::default();
            fluent.set_locale(locale);
            for id in ["project-name", "save", "name-required", "close-dirty"] {
                assert_eq!(catalog.text(id), fluent.text(id));
            }
            assert_eq!(
                catalog.resolve(&Message::count("saved", 42)).text,
                fluent.resolve(&Message::count("saved", 42)).text
            );
        }
        assert_eq!(
            catalog.translator_comment("project-name"),
            Some("Visible project name label.")
        );
        assert!(
            !catalog
                .resolve(&Message::new("saved"))
                .diagnostics
                .is_empty()
        );
        let empty = if format == CatalogFormat::Resx {
            "<root/>"
        } else {
            "<resources schema_version=\"1\" locale=\"fr\"/>"
        };
        let (mut fallback, warnings) = validated_resources(en, empty, format).unwrap();
        assert!(!warnings.is_empty());
        fallback.set_locale(Locale::French);
        assert_eq!(fallback.text("save"), "Save");
        assert!(
            !fallback
                .resolve(&Message::new("save"))
                .diagnostics
                .is_empty()
        );
        assert!(validated_resources(empty, fr, format).is_err());
    }
}
#[test]
fn resource_subset_rejects_unsafe_or_ambiguous_documents() {
    for format in [CatalogFormat::Resx, CatalogFormat::Xml] {
        let (en, fr) = samples(format);
        let mut bad = vec![
            en.replace("project-name", "unknown-key"),
            en.replace("<value>Save</value>", "<value/>"),
            en.replace("<value>Save</value>", "<value>A</value><value>B</value>"),
            en.replace("<value>Save</value>", "<value>{unknown}</value>"),
            en.replace("<value>Save</value>", "<value>&undeclared;</value>"),
            en.replace("<value>Save</value>", "<value>&#0;</value>"),
            format!("<!DOCTYPE root [<!ENTITY bad SYSTEM 'file:///never-read'>]>{en}"),
            format!("{en}{en}"),
            en.replace("version=\"1.0\"", "version=\"1.1\""),
            en.replace("encoding=\"utf-8\"", "encoding=\"utf-16\""),
            "x".repeat(65537),
        ];
        if format == CatalogFormat::Resx {
            for attr in [
                "type=\"System.Byte[]\"",
                "type=\"System.Resources.ResXFileRef, System.Windows.Forms\"",
                "mimetype=\"application/x-microsoft.net.object.binary.base64\"",
            ] {
                bad.push(en.replace("name=\"save\"", &format!("name=\"save\" {attr}")));
            }
            bad.push(en.replace("{0}", "{0:N2}"));
        } else {
            bad.push(en.replace("schema_version=\"1\"", "schema_version=\"2\""));
            bad.push(en.replace("locale=\"en\"", "locale=\"fr\""));
            bad.push(en.replace("{count}", "{0}"));
        }
        for source in bad {
            assert!(
                validated_resources(&source, fr, format).is_err(),
                "accepted {source}"
            );
        }
    }
}
#[test]
fn xml_text_and_cdata_are_literal_without_fluent_interpretation() {
    for format in [CatalogFormat::Resx, CatalogFormat::Xml] {
        let (en, fr) = samples(format);
        let en = en.replace(
            "<value>Save</value>",
            "<value>É &amp; &lt; <![CDATA[{{ $variable }}]]></value>",
        );
        let (catalog, _) = validated_resources(&en, fr, format).unwrap();
        assert_eq!(catalog.text("save"), "É & < { $variable }");
    }
}
#[test]
fn failed_resource_reload_preserves_pending_operation_and_draft() {
    use rustlibrary_corpus_ui::{
        model::Intent,
        project::{Command, Project},
    };
    for (format, folder, en_file, fr_file) in [
        (
            CatalogFormat::Resx,
            "resx",
            "Strings.resx",
            "Strings.fr.resx",
        ),
        (CatalogFormat::Xml, "xml", "en.xml", "fr.xml"),
    ] {
        let dir = std::env::temp_dir().join(format!(
            "rustlibrary-resources-{}-{folder}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let (en, fr) = samples(format);
        std::fs::write(dir.join(en_file), en).unwrap();
        std::fs::write(dir.join(fr_file), fr).unwrap();
        let mut loader = CatalogFiles {
            directory: Some(dir.clone()),
            format,
            diagnostic: None,
        };
        let mut project = Project::default();
        project.intent(Intent::Edit("name", "Captured".into()));
        project
            .command(Command::Save(project.draft.clone()))
            .unwrap();
        let operation = project.operation_id();
        project.intent(Intent::Edit("name", "Newer draft".into()));
        project.install_catalog(loader.reload().unwrap());
        std::fs::write(
            dir.join(en_file),
            en.replace("Project Configuration", "New heading"),
        )
        .unwrap();
        std::fs::write(dir.join(fr_file), "<broken>").unwrap();
        assert!(loader.reload().is_none());
        assert_eq!(project.view().title, "Project Configuration");
        assert_eq!(project.operation_id(), operation);
        assert_eq!(project.draft.name, "Newer draft");
        std::fs::write(dir.join(fr_file), fr).unwrap();
        project.install_catalog(loader.reload().unwrap());
        assert_eq!(project.view().title, "New heading");
        assert_eq!(project.operation_id(), operation);
        std::fs::remove_dir_all(dir).unwrap();
        assert!(
            load_directory_format(
                &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("locales")
                    .join(folder),
                format
            )
            .is_ok()
        );
    }
}
#[test]
fn automation_accepts_each_format_without_changing_json() {
    for format in ["resx", "xml"] {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("locales")
            .join(format);
        for valid in [true, false] {
            let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_ui-automation"));
            command.arg("--catalog-dir").arg(&dir).args([
                "--catalog-format",
                format,
                "--locale",
                "fr",
            ]);
            if valid {
                command.args(["--name", "Corpus"]);
            }
            let output = command.output().unwrap();
            if valid {
                assert!(output.status.success());
                assert_eq!(
                    String::from_utf8(output.stdout).unwrap().trim(),
                    r#"{"status":"saved","executions":1,"profile":"development"}"#
                );
                assert!(output.stderr.is_empty());
            } else {
                assert_eq!(output.status.code(), Some(2));
                assert!(output.stdout.is_empty());
                assert!(
                    String::from_utf8(output.stderr)
                        .unwrap()
                        .contains("obligatoire")
                );
            }
        }
    }
    for args in [
        vec!["--catalog-format", "xml"],
        vec!["--catalog-format", "unknown"],
        vec!["--catalog-format"],
        vec!["--catalog-format", "xml", "--catalog-format", "xml"],
    ] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_ui-automation"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
    }
}
