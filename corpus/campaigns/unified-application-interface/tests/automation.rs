use std::process::Command;

#[test]
fn automation_success_is_structured_and_has_no_diagnostics() {
    let output = Command::new(env!("CARGO_BIN_EXE_ui-automation"))
        .args([
            "--name",
            "Corpus",
            "--description",
            "Extra field",
            "--backups",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        r#"{"status":"saved","executions":1,"profile":"development"}"#
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn invalid_input_has_stable_failure_exit_without_success_output() {
    for args in [
        vec![],
        vec!["--unknown"],
        vec!["--name"],
        vec!["--name", "Valid", "--profile", "unknown"],
        vec!["--profile"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_ui-automation"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn automation_reports_the_selected_typed_profile() {
    for profile in ["development", "release", "test"] {
        let output = Command::new(env!("CARGO_BIN_EXE_ui-automation"))
            .args(["--name", "Corpus", "--profile", profile])
            .output()
            .unwrap();
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8(output.stdout).unwrap().trim(),
            format!(r#"{{"status":"saved","executions":1,"profile":"{profile}"}}"#)
        );
        assert!(output.stderr.is_empty());
    }
}

#[test]
fn locale_changes_human_errors_but_not_json() {
    for locale in ["en", "fr", "qps-ploc"] {
        let output = Command::new(env!("CARGO_BIN_EXE_ui-automation"))
            .args(["--name", "Corpus", "--locale", locale])
            .output()
            .unwrap();
        assert!(output.status.success());
        assert_eq!(
            String::from_utf8(output.stdout).unwrap().trim(),
            r#"{"status":"saved","executions":1,"profile":"development"}"#
        );
    }
    let output = Command::new(env!("CARGO_BIN_EXE_ui-automation"))
        .args(["--locale", "fr"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("obligatoire")
    );
}

#[test]
fn external_catalog_keeps_json_stable_and_bad_files_fail_before_work() {
    let dir = std::env::temp_dir().join(format!("rustlibrary-cli-catalog-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("en.ftl"), include_str!("../locales/en.ftl")).unwrap();
    std::fs::write(
        dir.join("fr.ftl"),
        include_str!("../locales/fr.ftl").replace(
            "Le nom du projet est obligatoire.",
            "Nom requis depuis le fichier.",
        ),
    )
    .unwrap();
    let run = |valid: bool| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ui-automation"));
        command
            .arg("--catalog-dir")
            .arg(&dir)
            .args(["--locale", "fr"]);
        if valid {
            command.args(["--name", "Corpus"]);
        }
        command.output().unwrap()
    };
    let output = run(true);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        r#"{"status":"saved","executions":1,"profile":"development"}"#
    );
    let output = run(false);
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("depuis le fichier")
    );
    std::fs::write(dir.join("fr.ftl"), "bad = {").unwrap();
    let output = run(true);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    for name in ["en.ftl", "fr.ftl"] {
        std::fs::remove_file(dir.join(name)).unwrap();
    }
    std::fs::remove_dir(dir).unwrap();
}
