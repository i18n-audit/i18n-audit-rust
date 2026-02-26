use i18n_audit_rust::loaders::TranslationRepositoryLoader;
use i18n_audit_rust::{AuditOptions, AuditRunner, RustSourceScanner};
use std::path::PathBuf;

fn fixture_root() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("fake-rust-app")
        .to_string_lossy()
        .to_string()
}

#[test]
fn scanner_detects_literal_and_dynamic_translation_calls() {
    let root = fixture_root();
    let scanner = RustSourceScanner::default();

    let result = scanner.scan(
        &[format!("{root}/src")],
        &["target".to_string(), "vendor".to_string()],
        false,
    );

    let keys = result.get_used_keys();
    assert!(keys.contains(&"auth.failed".to_string()));
    assert!(keys.contains(&"messages.welcome".to_string()));
    assert!(keys.contains(&"Reset Password".to_string()));

    let dynamic = result.get_dynamic_keys();
    assert!(!dynamic.is_empty());
}

#[test]
fn loader_reads_json_toml_and_yaml_keys() {
    let root = fixture_root();
    let loader = TranslationRepositoryLoader;

    let loaded = loader.load(
        Some(vec!["en".to_string()]),
        &[format!("{root}/locales")],
        &[],
    );

    assert_eq!(loaded.locales, vec!["en".to_string()]);
    let repo = loaded.repositories.get("en").expect("en repo exists");
    assert!(repo.all_keys.contains(&"auth.failed".to_string()));
    assert!(repo.all_keys.contains(&"messages.welcome".to_string()));
    assert!(repo.all_keys.contains(&"Reset Password".to_string()));
    assert!(repo.all_keys.contains(&"errors.not_found".to_string()));
}

#[test]
fn audit_runner_generates_expected_report_shape() {
    let root = fixture_root();
    let output = tempfile::NamedTempFile::new().expect("temp output file");

    let options = AuditOptions {
        root_path: root.clone(),
        locales: vec!["en".to_string()],
        paths: vec!["src".to_string()],
        exclude: vec!["target".to_string(), "vendor".to_string()],
        format: "json".to_string(),
        output: Some(output.path().to_string_lossy().to_string()),
        only_missing: false,
        only_unused: false,
        html: true,
        html_output: "target/test-i18n-audit.html".to_string(),
        lang_paths: vec!["locales".to_string()],
        follow_symlinks: false,
        fail_on_missing: false,
        fail_on_unused: false,
        log_path: "target/test-i18n-audit.log".to_string(),
        dashboard_url: "http://localhost/i18n-audit/latest".to_string(),
    };

    let runner = AuditRunner::default();
    let outcome = runner.run(&options).expect("runner succeeds");

    assert!(outcome.report.used_keys.contains(&"auth.failed".to_string()));
    assert!(outcome.report.unused_by_locale["en"].contains(&"messages.unused".to_string()));
    assert_eq!(outcome.report.missing_by_locale["en"], Vec::<String>::new());
    assert!(outcome.report.stats.dynamic_keys_total > 0);
    assert!(outcome.report.stats.per_locale.contains_key("en"));
    assert!(outcome.report.stats.per_locale["en"].total_translations >= 4);
}