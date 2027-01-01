use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
    sync::OnceLock,
    time::{Duration, SystemTime},
};
use tempfile::TempDir;
use time::OffsetDateTime;
use toe_tickling::*;

#[path = "support/fixture.rs"]
mod fixture;

fn now() -> OffsetDateTime {
    OffsetDateTime::now_utc()
}
fn fixture() -> TempDir {
    let dir = fixture::tempdir();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"));
    for path in READING_FILES.iter().chain(guide::SOURCES.iter()) {
        let target = dir.path().join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(source.join(path), target).unwrap();
    }
    for file in [
        ".gitignore",
        "LICENSE",
        "LICENSE-SCOPE.md",
        "CHANGELOG.md",
        ".github/workflows/validate.yml",
        "docs/VALIDATION.md",
        "docs/PYTHON_RUST_PARITY.md",
        "docs/archive/INITIAL_INSTRUCTION_AUDIT.md",
        "docs/archive/INITIAL_VALIDATION.md",
    ] {
        fs::create_dir_all(dir.path().join(file).parent().unwrap()).unwrap();
        fs::copy(source.join(file), dir.path().join(file)).unwrap();
    }
    fs::create_dir_all(dir.path().join("src")).unwrap();
    fs::write(
        dir.path().join("src/fixture.rs"),
        "pub const VALUE: u8 = 1;\n",
    )
    .unwrap();
    let policy = load_policy(dir.path()).unwrap();
    fs::write(dir.path().join("RULEBOOK.md"), render(&policy)).unwrap();
    guide::build(dir.path()).unwrap();
    write_json(
        &dir.path().join("policy/reading-manifest.json"),
        &current_manifest(dir.path()).unwrap(),
    )
    .unwrap();
    for args in [
        vec!["init", "-q"],
        vec!["add", "."],
        vec![
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "Fictional fixture",
        ],
    ] {
        let output = clean_git(dir.path(), &args);
        assert!(
            output.status.success(),
            "Git fixture operation failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    dir
}
fn complete(root: &Path) -> Audit {
    let mut audit = new_audit(root, "Validate a fictional isolated fixture".into()).unwrap();
    audit.recorded_at = "2026-10-15T12:00:00Z".into();
    audit.outcome = "complete".into();
    for receipt in &mut audit.reading {
        receipt.note = "Fictional application note for structural test only".into();
    }
    audit.evidence = BTreeMap::from([(
        "fixture".into(),
        "Fictional observation, not a real task-compliance claim".into(),
    )]);
    for check in audit.checks.iter_mut().chain(audit.acceptance.iter_mut()) {
        check.status = "pass".into();
        check.reason = "Fictional verified condition for structural fixture".into();
        check.evidence = vec!["fixture".into()];
    }
    audit
}
#[test]
fn rust_policy_requires_relevant_official_guidance_and_evidence() {
    let dir = fixture();
    let policy = load_policy(dir.path()).unwrap();
    let rust_rule = policy
        .rules
        .iter()
        .find(|rule| rule.id == "ENG-07" && rule.status == "active")
        .expect("Required Rust guidance verification rule is missing or inactive");
    assert!(
        rust_rule
            .requirement
            .contains("https://doc.rust-lang.org/stable/book/")
    );
    assert!(
        rust_rule
            .requirement
            .contains("https://doc.rust-lang.org/releases.html")
    );
    assert!(
        rust_rule
            .requirement
            .contains("project's pinned Rust compiler")
    );
    assert!(rust_rule.requirement.contains("original-language parity"));
    assert!(
        rust_rule
            .requirement
            .contains("Reading the entire Reference and every nested page is not required")
    );
    assert!(rust_rule.verification.contains("actually read"));
    assert!(rust_rule.requirement.contains("rustfmt"));
    assert!(
        rust_rule
            .verification
            .contains("Rust formatting/lint/testing")
    );
    let standing = fs::read_to_string(dir.path().join("rules/30-engineering.md")).unwrap();
    assert!(standing.contains("- **ENG-020**"));
    assert!(standing.contains("https://doc.rust-lang.org/stable/book/"));
    assert!(standing.contains("https://doc.rust-lang.org/releases.html"));
    assert!(standing.contains("an exhaustive reading of every Reference page is NOT required"));
}

fn clean_git(root: &Path, args: &[&str]) -> std::process::Output {
    let mut command = Command::new("git");
    command.args(args).current_dir(root);
    for (key, _) in std::env::vars_os() {
        if key
            .to_string_lossy()
            .to_ascii_uppercase()
            .starts_with("GIT_")
        {
            command.env_remove(key);
        }
    }
    command.output().unwrap()
}

fn normalize_fsmonitor_path(path: &str) -> String {
    let path = path.replace('\\', "/");
    let path = if path
        .get(..8)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("//?/UNC/"))
    {
        format!("//{}", &path[8..])
    } else if path
        .get(..4)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("//?/"))
    {
        path[4..].to_owned()
    } else {
        path
    };

    let bytes = path.as_bytes();
    if bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'/' {
        format!(
            "/{}/{}",
            (bytes[0] as char).to_ascii_lowercase(),
            &path[3..]
        )
    } else {
        path
    }
}

fn git_test_helper_command(path: &Path, mode: &str) -> String {
    let path = normalize_fsmonitor_path(&path.to_string_lossy());
    format!("'{}' {mode}", path.replace('\'', "'\\''"))
}

#[test]
fn git_test_helper_command_normalizes_windows_drive_unc_and_extended_paths() {
    for (path, expected) in [
        (
            r"C:\Task Dir\git-test-helper.exe",
            "'/c/Task Dir/git-test-helper.exe' fsmonitor",
        ),
        (
            r"\\server\share\Task Dir\git-test-helper.exe",
            "'//server/share/Task Dir/git-test-helper.exe' fsmonitor",
        ),
        (
            r"\\?\C:\Task Dir\git-test-helper.exe",
            "'/c/Task Dir/git-test-helper.exe' fsmonitor",
        ),
        (
            r"\\?\UNC\server\share\Task Dir\git-test-helper.exe",
            "'//server/share/Task Dir/git-test-helper.exe' fsmonitor",
        ),
    ] {
        assert_eq!(
            git_test_helper_command(Path::new(path), "fsmonitor"),
            expected
        );
    }
}

fn git_test_helper_binary() -> &'static Path {
    static HELPER: OnceLock<(TempDir, std::path::PathBuf)> = OnceLock::new();
    let (_, executable) = HELPER.get_or_init(|| {
        let directory = tempfile::tempdir().unwrap();
        let executable = directory.path().join(if cfg!(windows) {
            "git-test-helper.exe"
        } else {
            "git-test-helper"
        });
        let source = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("support")
            .join("git-test-helper.rs");
        let compilation = Command::new("rustc")
            .args(["--edition=2024"])
            .arg(source)
            .arg("-o")
            .arg(&executable)
            .output()
            .unwrap();
        assert!(
            compilation.status.success(),
            "Rust Git test helper compilation failed: {}",
            String::from_utf8_lossy(&compilation.stderr)
        );
        (directory, executable)
    });
    executable.as_path()
}

#[test]
fn rust_git_test_helper_supports_clean_process_and_fsmonitor_modes() {
    let dir = fixture();
    let helper = git_test_helper_binary();
    let payload = b"Fictional filter payload\n";
    let mut clean = Command::new(helper)
        .arg("clean")
        .current_dir(dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    clean.stdin.take().unwrap().write_all(payload).unwrap();
    let clean = clean.wait_with_output().unwrap();
    assert!(clean.status.success());
    assert_eq!(clean.stdout, payload);
    assert!(dir.path().join(".git/filter-probe-ran").is_file());

    let process = Command::new(helper)
        .arg("process")
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(!process.status.success());
    assert!(dir.path().join(".git/filter-process-probe-ran").is_file());

    let fsmonitor = Command::new(helper)
        .arg("fsmonitor")
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(fsmonitor.status.success());
    assert_eq!(fsmonitor.stdout, b"noop\0");
}

fn add_linked_worktree(repository: &Path, target: &Path) {
    let target = target.to_string_lossy().into_owned();
    let output = clean_git(
        repository,
        &["worktree", "add", "--detach", &target, "HEAD"],
    );
    assert!(
        output.status.success(),
        "Linked-worktree fixture failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(Path::new(&target).join(".git").is_file());
}

fn commit_fixture(root: &Path, name: &str) {
    for args in [
        vec!["init", "-q"],
        vec!["add", "fixture.txt"],
        vec![
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            name,
        ],
    ] {
        if args.first() == Some(&"add") {
            fs::write(root.join("fixture.txt"), "Fictional fixture\n").unwrap();
        }
        let output = clean_git(root, &args);
        assert!(
            output.status.success(),
            "Git fixture operation failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn baseline_and_declared_receipt_pass() {
    let dir = fixture();
    let policy = check_repo(dir.path(), now().date()).unwrap();
    let audit = complete(dir.path());
    assert_eq!(
        audit.checks.len(),
        toe_tickling::guide::module_ids(dir.path()).unwrap().len()
            + policy
                .rules
                .iter()
                .filter(|rule| rule.status == "active")
                .count()
    );
    validate_audit(dir.path(), &policy, &audit, now()).unwrap();
}

#[test]
fn required_research_prevalence_rule_cannot_be_removed() {
    let dir = fixture();
    let source_path = dir.path().join("rules/20-research.md");
    let source = fs::read_to_string(&source_path).unwrap();
    assert!(source.contains("- **RES-013**"));
    let generated_guide = fs::read_to_string(dir.path().join("GUIDEBOOK.md")).unwrap();
    assert!(generated_guide.contains("<!-- Source: rules/20-research.md -->"));
    assert!(generated_guide.contains("- **RES-013**"));
    assert!(
        toe_tickling::guide::module_ids(dir.path())
            .unwrap()
            .contains("RES-013")
    );

    let without_required_rule = source
        .lines()
        .filter(|line| !line.starts_with("- **RES-013**"))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(&source_path, without_required_rule).unwrap();

    let error = toe_tickling::guide::module_ids(dir.path()).unwrap_err();
    assert!(
        error.contains("Missing existing standing rule RES-013"),
        "Unexpected validation error: {error}"
    );
}

#[test]
fn all_portable_prompts_follow_a_configured_branch_change() {
    let dir = fixture();
    let path = dir.path().join("policy.json");
    let mut policy: serde_json::Value = read_json(&path).unwrap();
    policy["default_branch"] = serde_json::json!("release/verified");
    write_json(&path, &policy).unwrap();
    guide::build(dir.path()).unwrap();
    for name in ["STANDING_MEMORY.md", "USE_WITH_ANY_MODEL.md"] {
        let prompt = fs::read_to_string(dir.path().join("prompts").join(name)).unwrap();
        assert!(
            prompt.contains("/blob/release/verified/GUIDEBOOK.md"),
            "{name}"
        );
        assert!(!prompt.contains("/blob/main/"), "{name}");
    }
}

#[test]
fn invalid_branch_cannot_redirect_a_portable_prompt() {
    let dir = fixture();
    let path = dir.path().join("policy.json");
    let mut policy: serde_json::Value = read_json(&path).unwrap();
    for branch in [
        "",
        "../other",
        "release//other",
        "/other",
        "branch?alt",
        "main#other",
        "v\nmore",
        "test.lock",
        "test..tag",
        "refs/heads/main",
        "abcdef0123456789abcdef0123456789abcdef01",
    ] {
        policy["default_branch"] = serde_json::json!(branch);
        write_json(&path, &policy).unwrap();
        assert!(guide::build(dir.path()).is_err(), "{branch:?}");
    }
}

#[test]
fn required_configuration_and_secrets_rules_cannot_be_removed_before_regeneration() {
    for (source, id) in [
        ("rules/30-engineering.md", "ENG-021"),
        ("rules/40-security.md", "SEC-009"),
        ("rules/40-security.md", "SEC-010"),
    ] {
        let dir = fixture();
        let root = dir.path();
        let path = root.join(source);
        let original = fs::read_to_string(&path).unwrap();
        let marker = format!("- **{id}**");
        assert_eq!(
            original
                .lines()
                .filter(|line| line.starts_with(&marker))
                .count(),
            1
        );
        let guide = fs::read(root.join("GUIDEBOOK.md")).unwrap();
        let lock = fs::read(root.join("guidebook-lock.json")).unwrap();
        let remaining = original
            .split_inclusive('\n')
            .filter(|line| !line.starts_with(&marker))
            .collect::<String>();
        fs::write(path, remaining).unwrap();
        let error = toe_tickling::guide::build(root).unwrap_err();
        assert!(
            error.contains(&format!("Missing existing standing rule {id}")),
            "{error}"
        );
        assert_eq!(fs::read(root.join("GUIDEBOOK.md")).unwrap(), guide);
        assert_eq!(fs::read(root.join("guidebook-lock.json")).unwrap(), lock);
    }
}

fn assert_source_change_rejects_audits(path: &str, staged: bool) {
    let dir = fixture();
    assert!(
        clean_git(dir.path(), &["config", "status.showUntrackedFiles", "no"])
            .status
            .success()
    );
    let policy = load_policy(dir.path()).unwrap();
    let audit = complete(dir.path());
    validate_audit(dir.path(), &policy, &audit, now()).unwrap();
    let manifest = current_manifest(dir.path()).unwrap();
    let changed_content = "// FICTIONAL_PRIVATE_SOURCE_VALUE\npub const VALUE: u8 = 2;\n";
    fs::write(dir.path().join(path), changed_content).unwrap();
    if staged {
        assert!(clean_git(dir.path(), &["add", "--", path]).status.success());
    }
    let head = clean_git(dir.path(), &["rev-parse", "HEAD"]);
    assert!(head.status.success());
    assert_eq!(
        String::from_utf8(head.stdout).unwrap().trim(),
        audit.repository_revision
    );
    assert_eq!(
        current_manifest(dir.path()).unwrap().documents,
        manifest.documents
    );

    for error in [
        new_audit(dir.path(), "Fictional dirty-source task".into()).unwrap_err(),
        validate_audit(dir.path(), &policy, &audit, now()).unwrap_err(),
    ] {
        assert!(
            error.contains("clean"),
            "Unexpected audit rejection: {error}"
        );
        assert!(!error.contains(path));
        assert!(!error.contains(Path::new(path).file_name().unwrap().to_str().unwrap()));
        assert!(!error.contains(dir.path().to_string_lossy().as_ref()));
        for line in changed_content.lines() {
            assert!(!error.contains(line));
        }
        for status in [" M ", "M  ", "?? "] {
            assert!(!error.contains(status));
        }
    }
}

#[test]
fn staged_source_changes_reject_creation_and_invalidate_existing_receipts() {
    assert_source_change_rejects_audits("src/fixture.rs", true);
}

#[test]
fn unstaged_source_changes_reject_creation_and_invalidate_existing_receipts() {
    assert_source_change_rejects_audits("src/fixture.rs", false);
}

#[test]
fn untracked_source_changes_reject_creation_and_invalidate_existing_receipts() {
    assert_source_change_rejects_audits("src/private-untracked-fixture.rs", false);
}

#[test]
fn same_size_tracked_changes_reject_audits_when_git_stat_cache_matches() {
    let dir = fixture();
    let policy = load_policy(dir.path()).unwrap();
    let audit = complete(dir.path());
    hide_same_size_tracked_change_from_stat_cache(dir.path());

    for error in [
        new_audit(dir.path(), "Fictional stat-cache task".into()).unwrap_err(),
        validate_audit(dir.path(), &policy, &audit, now()).unwrap_err(),
    ] {
        assert!(error.contains("clean"), "Unexpected audit error: {error}");
        assert!(!error.contains("src/fixture.rs"));
        assert!(!error.contains("pub const VALUE"));
        assert!(!error.contains(dir.path().to_string_lossy().as_ref()));
    }
}

fn hide_same_size_tracked_change_from_stat_cache(root: &Path) {
    let tracked = root.join("src/fixture.rs");
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&tracked)
        .unwrap();
    let cached_modified = SystemTime::UNIX_EPOCH + Duration::from_secs(1_600_000_000);
    file.set_times(fs::FileTimes::new().set_modified(cached_modified))
        .unwrap();
    assert!(
        clean_git(root, &["config", "core.trustctime", "false"])
            .status
            .success()
    );
    let refreshed = clean_git(root, &["update-index", "--refresh"]);
    assert!(
        refreshed.status.success(),
        "Index refresh failed: {}",
        String::from_utf8_lossy(&refreshed.stderr)
    );
    let cached_modified = fs::metadata(&tracked).unwrap().modified().unwrap();

    fs::write(&tracked, "pub const VALUE: u8 = 2;\n").unwrap();
    fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&tracked)
        .unwrap()
        .set_times(fs::FileTimes::new().set_modified(cached_modified))
        .unwrap();

    let ordinary_status = clean_git(
        root,
        &[
            "-c",
            "core.trustctime=false",
            "status",
            "--porcelain=v1",
            "--untracked-files=all",
        ],
    );
    assert!(ordinary_status.status.success());
    assert!(
        ordinary_status.stdout.is_empty(),
        "Fixture did not reproduce the Git stat-cache blind spot: {}",
        String::from_utf8_lossy(&ordinary_status.stdout)
    );
}

fn assert_hidden_source_change_rejects_audits(index_flag: &str) {
    let dir = fixture();
    let policy = load_policy(dir.path()).unwrap();
    let audit = complete(dir.path());
    let path = "src/fixture.rs";
    let changed_content = "// FICTIONAL_PRIVATE_SOURCE_VALUE\npub const VALUE: u8 = 2;\n";
    assert!(
        clean_git(dir.path(), &["update-index", index_flag, "--", path])
            .status
            .success()
    );
    fs::write(dir.path().join(path), changed_content).unwrap();

    // Git's ordinary status hides this tracked change when either index flag is set.
    let status = clean_git(
        dir.path(),
        &[
            "status",
            "--porcelain=v1",
            "--untracked-files=all",
            "--ignore-submodules=none",
        ],
    );
    assert!(status.status.success());
    assert!(status.stdout.is_empty());

    for error in [
        new_audit(dir.path(), "Fictional hidden-source task".into()).unwrap_err(),
        validate_audit(dir.path(), &policy, &audit, now()).unwrap_err(),
    ] {
        assert!(
            error.contains("complete Git checkout"),
            "Unexpected audit rejection: {error}"
        );
        assert!(!error.contains(path));
        assert!(!error.contains("FICTIONAL_PRIVATE_SOURCE_VALUE"));
        assert!(!error.contains(dir.path().to_string_lossy().as_ref()));
    }
}

#[test]
fn active_clean_filter_is_rejected_before_git_status_or_hashing() {
    let dir = fixture();
    install_filter_attributes(&dir, "*.rs filter=audit-probe\n");
    configure_audit_filter_probe(dir.path(), "audit-probe");
    modify_filtered_source(dir.path());

    assert_audit_rejects_active_filter(dir.path());
}

#[test]
fn ambiguous_filter_clean_commands_are_neutralized_before_status_or_hashing() {
    for driver in ["unspecified", "unset"] {
        let dir = fixture();
        install_filter_attributes(&dir, &format!("*.rs filter={driver}\n"));
        hide_same_size_tracked_change_from_stat_cache(dir.path());
        configure_audit_filter_probe(dir.path(), driver);

        let result = new_audit(dir.path(), "Fictional ambiguous-filter task".into());
        assert!(
            !dir.path().join(".git/filter-probe-ran").exists(),
            "Audit invoked the ambiguous {driver} clean filter"
        );
        let error = result.unwrap_err();
        assert!(!error.contains("src/fixture.rs"));
        assert!(!error.contains("pub const VALUE"));
        assert!(!error.contains(dir.path().to_string_lossy().as_ref()));
    }
}

#[test]
fn inactive_ambiguous_filter_states_do_not_run_configured_drivers() {
    for (attributes, driver) in [
        ("*.rs -filter\n", "unset"),
        ("*.rs !filter\n", "unspecified"),
    ] {
        let dir = fixture();
        install_filter_attributes(&dir, attributes);
        configure_audit_filter_probe(dir.path(), driver);

        let result = new_audit(dir.path(), "Fictional inactive-filter task".into());
        assert!(
            !dir.path().join(".git/filter-probe-ran").exists(),
            "Inactive {driver} filter unexpectedly ran"
        );
        assert!(
            result.is_ok(),
            "Inactive {driver} state blocked a clean audit"
        );
    }
}

#[test]
fn active_clean_filter_invalidates_receipt_before_git_status() {
    let dir = fixture();
    let policy = load_policy(dir.path()).unwrap();
    let audit = complete(dir.path());
    install_filter_attributes(&dir, "*.rs filter=audit-probe\n");
    configure_audit_filter_probe(dir.path(), "audit-probe");
    modify_filtered_source(dir.path());

    let result = validate_audit(dir.path(), &policy, &audit, now());
    assert!(
        !dir.path().join(".git/filter-probe-ran").exists(),
        "Audit validation invoked an external clean filter"
    );
    let error = result.unwrap_err();
    assert!(
        error.contains("complete Git checkout"),
        "Active external filter should invalidate the receipt: {error}"
    );
    assert!(!error.contains(dir.path().to_string_lossy().as_ref()));
}

#[test]
fn ambiguous_filter_process_commands_do_not_run_during_receipt_validation() {
    for driver in ["unspecified", "unset"] {
        let dir = fixture();
        let policy = load_policy(dir.path()).unwrap();
        let audit = complete(dir.path());
        install_filter_attributes(&dir, &format!("*.rs filter={driver}\n"));
        hide_same_size_tracked_change_from_stat_cache(dir.path());
        configure_audit_process_filter_probe(dir.path(), driver);

        let result = validate_audit(dir.path(), &policy, &audit, now());
        assert!(
            !dir.path().join(".git/filter-process-probe-ran").exists(),
            "Audit validation invoked the ambiguous {driver} process filter"
        );
        let error = result.unwrap_err();
        assert!(!error.contains("src/fixture.rs"));
        assert!(!error.contains("pub const VALUE"));
        assert!(!error.contains(dir.path().to_string_lossy().as_ref()));
    }
}

#[test]
fn cached_clean_filter_is_rejected_even_when_worktree_attribute_disables_it() {
    let dir = fixture();
    install_filter_attributes(&dir, "*.rs filter=audit-probe\n");
    fs::write(dir.path().join(".gitattributes"), "*.rs -filter\n").unwrap();
    configure_audit_filter_probe(dir.path(), "audit-probe");

    assert_audit_rejects_active_filter(dir.path());
}

#[test]
fn worktree_clean_filter_is_rejected_before_git_status() {
    let dir = fixture();
    install_filter_attributes(&dir, "*.rs -filter\n");
    fs::write(
        dir.path().join(".gitattributes"),
        "*.rs filter=audit-probe\n",
    )
    .unwrap();
    configure_audit_filter_probe(dir.path(), "audit-probe");
    modify_filtered_source(dir.path());

    assert_audit_rejects_active_filter(dir.path());
}

fn install_filter_attributes(dir: &TempDir, attributes: &str) {
    fs::write(dir.path().join(".gitattributes"), attributes).unwrap();
    assert!(
        clean_git(dir.path(), &["add", "--", ".gitattributes"])
            .status
            .success()
    );
    assert!(
        clean_git(
            dir.path(),
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-qm",
                "Fictional filter fixture",
            ],
        )
        .status
        .success()
    );
}

fn configure_audit_filter_probe(root: &Path, driver: &str) {
    let clean_key = format!("filter.{driver}.clean");
    let required_key = format!("filter.{driver}.required");
    let clean_command = git_test_helper_command(git_test_helper_binary(), "clean");
    assert!(
        clean_git(
            root,
            &["config", clean_key.as_str(), clean_command.as_str()]
        )
        .status
        .success()
    );
    assert!(
        clean_git(root, &["config", required_key.as_str(), "true"])
            .status
            .success()
    );
}

fn configure_audit_process_filter_probe(root: &Path, driver: &str) {
    let process_key = format!("filter.{driver}.process");
    let required_key = format!("filter.{driver}.required");
    let process_command = git_test_helper_command(git_test_helper_binary(), "process");
    assert!(
        clean_git(
            root,
            &["config", process_key.as_str(), process_command.as_str()],
        )
        .status
        .success()
    );
    assert!(
        clean_git(root, &["config", required_key.as_str(), "true"])
            .status
            .success()
    );
}

fn modify_filtered_source(root: &Path) {
    fs::write(root.join("src/fixture.rs"), "pub const VALUE: u8 = 22;\n").unwrap();
}

fn assert_audit_rejects_active_filter(root: &Path) {
    let result = new_audit(root, "Fictional filter task".into());
    assert!(
        !root.join(".git/filter-probe-ran").exists(),
        "Audit invoked an external clean filter"
    );
    let error = result.unwrap_err();
    assert!(
        error.contains("complete Git checkout"),
        "Active filter attribute should fail closed before status or hashing: {error}"
    );
    assert!(!error.contains("src/fixture.rs"));
    assert!(!error.contains(root.to_string_lossy().as_ref()));
}

#[test]
fn assume_unchanged_source_changes_reject_creation_and_invalidate_receipts() {
    assert_hidden_source_change_rejects_audits("--assume-unchanged");
}

#[test]
fn skip_worktree_source_changes_reject_creation_and_invalidate_receipts() {
    assert_hidden_source_change_rejects_audits("--skip-worktree");
}

#[test]
fn fsmonitor_valid_source_changes_reject_creation_and_invalidate_receipts() {
    let dir = fixture();
    let policy = load_policy(dir.path()).unwrap();
    let audit = complete(dir.path());
    let path = "src/fixture.rs";
    let hook_command = git_test_helper_command(git_test_helper_binary(), "fsmonitor");
    assert!(
        clean_git(dir.path(), &["config", "core.fsmonitorHookVersion", "2"])
            .status
            .success()
    );
    assert!(
        clean_git(
            dir.path(),
            &["config", "core.fsmonitor", hook_command.as_str()],
        )
        .status
        .success()
    );
    assert!(
        clean_git(dir.path(), &["update-index", "--fsmonitor"])
            .status
            .success()
    );
    assert!(
        clean_git(
            dir.path(),
            &["update-index", "--fsmonitor-valid", "--", path]
        )
        .status
        .success()
    );
    let flag = clean_git(dir.path(), &["ls-files", "-f", "--", path]);
    assert!(flag.status.success());
    assert!(String::from_utf8_lossy(&flag.stdout).starts_with("h "));

    let changed_content = "// FICTIONAL_PRIVATE_SOURCE_VALUE\npub const VALUE: u8 = 2;\n";
    fs::write(dir.path().join(path), changed_content).unwrap();
    let ordinary_status = clean_git(
        dir.path(),
        &[
            "status",
            "--porcelain=v1",
            "--untracked-files=all",
            "--ignore-submodules=none",
        ],
    );
    assert!(ordinary_status.status.success());
    assert!(ordinary_status.stdout.is_empty());

    for error in [
        new_audit(dir.path(), "Fictional fsmonitor-hidden task".into()).unwrap_err(),
        validate_audit(dir.path(), &policy, &audit, now()).unwrap_err(),
    ] {
        assert!(
            error.contains("clean"),
            "Unexpected audit rejection: {error}"
        );
        assert!(!error.contains(path));
        assert!(!error.contains("FICTIONAL_PRIVATE_SOURCE_VALUE"));
        assert!(!error.contains(dir.path().to_string_lossy().as_ref()));
    }
}

#[test]
fn clean_source_tree_allows_audits_with_ignored_private_and_build_outputs() {
    let dir = fixture();
    let policy = load_policy(dir.path()).unwrap();
    fs::write(dir.path().join(".env"), "FICTIONAL_IGNORED_PRIVATE_VALUE\n").unwrap();
    fs::create_dir_all(dir.path().join("target")).unwrap();
    fs::write(
        dir.path().join("target/fixture-output"),
        "Fictional output\n",
    )
    .unwrap();
    let status = clean_git(
        dir.path(),
        &["status", "--porcelain=v1", "--untracked-files=all"],
    );
    assert!(status.status.success());
    assert!(status.stdout.is_empty());
    let audit = complete(dir.path());
    assert_eq!(audit.schema_version, 1);
    validate_audit(dir.path(), &policy, &audit, now()).unwrap();
}

#[test]
fn template_is_never_completion() {
    let dir = fixture();
    let policy = load_policy(dir.path()).unwrap();
    let audit = new_audit(dir.path(), "Fictional unfinished task".into()).unwrap();
    assert!(validate_audit(dir.path(), &policy, &audit, now()).is_err());
}
#[test]
fn changed_guidance_invalidates_manifest_and_receipt() {
    let dir = fixture();
    let policy = load_policy(dir.path()).unwrap();
    let mut audit = complete(dir.path());
    fs::write(dir.path().join("AGENTS.md"), "# Changed instructions\n").unwrap();
    assert!(
        check_repo(dir.path(), now().date())
            .unwrap_err()
            .contains("manifest")
    );
    // Keep the receipt's HEAD current so this isolates the reading-hash check.
    assert!(
        clean_git(dir.path(), &["add", "AGENTS.md"])
            .status
            .success()
    );
    assert!(
        clean_git(
            dir.path(),
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-qm",
                "Fictional changed guidance",
            ],
        )
        .status
        .success()
    );
    let head = clean_git(dir.path(), &["rev-parse", "HEAD"]);
    assert!(head.status.success());
    audit.repository_revision = String::from_utf8(head.stdout).unwrap().trim().to_owned();
    assert!(
        validate_audit(dir.path(), &policy, &audit, now())
            .unwrap_err()
            .contains("reading")
    );
}
#[test]
fn missing_intake_document_fails() {
    let dir = fixture();
    fs::remove_file(dir.path().join("docs/ADOPTION.md")).unwrap();
    assert!(check_repo(dir.path(), now().date()).is_err());
}
#[test]
fn canonical_change_requires_render() {
    let dir = fixture();
    let mut policy = load_policy(dir.path()).unwrap();
    policy.rules[0]
        .requirement
        .push_str(" Additional requirement.");
    write_json(&dir.path().join("policy/rules.json"), &policy).unwrap();
    assert!(
        check_repo(dir.path(), now().date())
            .unwrap_err()
            .contains("RULEBOOK")
    );
}
#[test]
fn duplicate_unknown_missing_rule_checks_fail() {
    let dir = fixture();
    let policy = load_policy(dir.path()).unwrap();
    let mut duplicate = complete(dir.path());
    duplicate.checks.push(duplicate.checks[0].clone());
    assert!(validate_audit(dir.path(), &policy, &duplicate, now()).is_err());
    let mut unknown = complete(dir.path());
    unknown.checks[0].id = "FAKE-01".into();
    assert!(validate_audit(dir.path(), &policy, &unknown, now()).is_err());
    let mut missing = complete(dir.path());
    missing.checks.pop();
    assert!(validate_audit(dir.path(), &policy, &missing, now()).is_err());
}
#[test]
fn missing_or_fictional_placeholder_evidence_fails() {
    let dir = fixture();
    let policy = load_policy(dir.path()).unwrap();
    let mut audit = complete(dir.path());
    audit.evidence.clear();
    assert!(validate_audit(dir.path(), &policy, &audit, now()).is_err());
    let mut audit = complete(dir.path());
    audit.checks[0].evidence.clear();
    assert!(validate_audit(dir.path(), &policy, &audit, now()).is_err());
    let mut audit = complete(dir.path());
    audit.reading[0].note = "TODO fill this in eventually".into();
    assert!(validate_audit(dir.path(), &policy, &audit, now()).is_err());
}
#[test]
fn blocked_failed_or_waived_acceptance_cannot_pass() {
    let dir = fixture();
    let policy = load_policy(dir.path()).unwrap();
    for status in ["blocked", "fail", "not-applicable"] {
        let mut audit = complete(dir.path());
        audit.acceptance[0].status = status.into();
        assert!(validate_audit(dir.path(), &policy, &audit, now()).is_err());
    }
    let mut audit = complete(dir.path());
    audit.acceptance.clear();
    assert!(validate_audit(dir.path(), &policy, &audit, now()).is_err());
}
#[test]
fn not_applicable_requires_reason_and_cannot_hide_global_rules() {
    let dir = fixture();
    let policy = load_policy(dir.path()).unwrap();
    let scoped = policy
        .rules
        .iter()
        .position(|r| r.scope != "global")
        .unwrap();
    let mut audit = complete(dir.path());
    audit.checks[scoped].status = "not-applicable".into();
    audit.checks[scoped].reason = "This isolated documentation task does not run automation".into();
    validate_audit(dir.path(), &policy, &audit, now()).unwrap();
    audit.checks[scoped].reason.clear();
    assert!(validate_audit(dir.path(), &policy, &audit, now()).is_err());
    let mut audit = complete(dir.path());
    audit.checks[0].status = "not-applicable".into();
    assert!(validate_audit(dir.path(), &policy, &audit, now()).is_err());
}
#[test]
fn duplicate_and_incomplete_reading_fail() {
    let dir = fixture();
    let policy = load_policy(dir.path()).unwrap();
    let mut audit = complete(dir.path());
    audit.reading.push(audit.reading[0].clone());
    assert!(validate_audit(dir.path(), &policy, &audit, now()).is_err());
    let mut audit = complete(dir.path());
    audit.reading.pop();
    assert!(validate_audit(dir.path(), &policy, &audit, now()).is_err());
}
#[test]
fn future_timestamp_and_wrong_revision_fail() {
    let dir = fixture();
    let policy = load_policy(dir.path()).unwrap();
    let mut audit = complete(dir.path());
    let as_of = now();
    let later = as_of + Duration::from_secs(1);
    audit.recorded_at = later
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap();
    assert_eq!(
        validate_audit(dir.path(), &policy, &audit, as_of).unwrap_err(),
        "Audit timestamp must be UTC and not in future"
    );
    validate_audit(dir.path(), &policy, &audit, later).unwrap();
    let mut audit = complete(dir.path());
    audit.repository_revision = "a".repeat(40);
    assert!(validate_audit(dir.path(), &policy, &audit, now()).is_err());
}
#[test]
fn invalid_duplicate_overdue_and_future_review_metadata_fail() {
    let dir = fixture();
    let baseline = load_policy(dir.path()).unwrap();
    let today = policy_date_at(now()).unwrap();
    let mut duplicate = baseline.clone();
    duplicate.rules.push(duplicate.rules[0].clone());
    assert!(validate_policy(&duplicate, today).is_err());
    let mut invalid = baseline.clone();
    invalid.rules[0].scope = "anything".into();
    assert!(validate_policy(&invalid, today).is_err());
    let mut overdue = baseline.clone();
    let yesterday = today.previous_day().unwrap();
    overdue.rules[0].review_due = yesterday.to_string();
    overdue.rules[0].reviewed_on = yesterday.previous_day().unwrap().to_string();
    assert!(
        validate_policy(&overdue, today)
            .unwrap_err()
            .contains("Overdue")
    );
    let mut future = baseline;
    let tomorrow = today.next_day().unwrap();
    future.rules[0].reviewed_on = tomorrow.to_string();
    future.rules[0].review_due = tomorrow.next_day().unwrap().to_string();
    assert_eq!(
        validate_policy(&future, today).unwrap_err(),
        format!("Invalid review dates {}", future.rules[0].id)
    );
    future.rules[0].reviewed_on = today.to_string();
    validate_policy(&future, today).unwrap();
}

#[test]
fn policy_date_uses_new_york_calendar_across_summer_and_winter_midnight() {
    let rfc3339 = time::format_description::well_known::Rfc3339;
    let cases = [
        ("2026-07-15T03:59:59Z", "2026-07-14"),
        ("2026-07-15T04:00:00Z", "2026-07-15"),
        ("2026-01-01T04:59:59Z", "2025-12-31"),
        ("2026-01-01T05:00:00Z", "2026-01-01"),
    ];
    for (instant, expected_date) in cases {
        let instant = OffsetDateTime::parse(instant, &rfc3339).unwrap();
        assert_eq!(policy_date_at(instant).unwrap().to_string(), expected_date);
    }
}

#[test]
fn primary_validator_rejects_missing_stable_verification_rule() {
    let dir = fixture();
    let mut policy = load_policy(dir.path()).unwrap();
    policy.rules.retain(|rule| rule.id != "AUTH-01");
    assert!(
        validate_policy(&policy, policy_date_at(now()).unwrap())
            .unwrap_err()
            .contains("AUTH-01")
    );
}

#[test]
fn new_audit_binds_the_checkout_head_not_ambient_git_repository_overrides() {
    let checkout = fixture();
    let linked_sandbox = fixture::tempdir();
    let selected = linked_sandbox.path().join("selected-worktree");
    add_linked_worktree(checkout.path(), &selected);
    let alternate = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(
        alternate.path().join("README.md"),
        "Fictional alternate repository\n",
    )
    .unwrap();
    for args in [
        vec!["init", "-q"],
        vec!["add", "README.md"],
        vec![
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "Fictional alternate HEAD",
        ],
    ] {
        assert!(
            Command::new("git")
                .args(args)
                .current_dir(alternate.path())
                .status()
                .unwrap()
                .success()
        );
    }
    let head = |root: &Path| {
        let output = Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(root)
            .output()
            .unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    };
    let checkout_head = head(&selected);
    let alternate_head = head(alternate.path());
    assert_ne!(checkout_head, alternate_head);

    let output_path = outside.path().join("audit.json");
    let mut command = Command::new(env!("CARGO_BIN_EXE_toe-tickling"));
    command
        .env("GIT_DIR", alternate.path().join(".git"))
        .env("GIT_WORK_TREE", &selected)
        .env("GIT_COMMON_DIR", alternate.path().join(".git"))
        .env("GIT_INDEX_FILE", alternate.path().join(".git/index"))
        .arg("--root")
        .arg(&selected)
        .args([
            "new-audit",
            "--task",
            "Fictional isolated Git environment regression",
            "--output",
        ])
        .arg(&output_path);
    let output = command.output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let audit: Audit = read_json(&output_path).unwrap();
    assert_eq!(audit.repository_revision, checkout_head);

    let mut spoofed = complete(&selected);
    spoofed.repository_revision = alternate_head;
    let spoofed_path = outside.path().join("spoofed.json");
    write_json(&spoofed_path, &spoofed).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_toe-tickling"))
        .arg("--root")
        .arg(&selected)
        .arg("check")
        .arg("--audit")
        .arg(spoofed_path)
        .env("GIT_DIR", alternate.path().join(".git"))
        .env("GIT_WORK_TREE", alternate.path())
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("Audit revision does not match checkout HEAD")
    );
}

#[test]
fn every_existing_verification_id_must_survive_policy_updates() {
    let dir = fixture();
    let baseline = load_policy(dir.path()).unwrap();
    for removed in &baseline.rules {
        let mut policy = baseline.clone();
        policy.rules.retain(|rule| rule.id != removed.id);
        assert!(
            validate_policy(&policy, now().date()).is_err(),
            "silently deleted {}",
            removed.id
        );
    }
}

#[test]
fn verification_rules_can_evolve_without_deleting_history() {
    let dir = fixture();
    let mut policy = load_policy(dir.path()).unwrap();
    let mut successor = policy.rules[0].clone();
    successor.id = "AUTH-07".into();
    successor.supersedes = vec![policy.rules[0].id.clone()];
    policy.rules[0].status = "superseded".into();
    policy.rules.push(successor);
    validate_policy(&policy, now().date()).unwrap();
}

#[test]
fn supersession_missing_replacement_active_target_and_cycles_fail() {
    let dir = fixture();
    let baseline = load_policy(dir.path()).unwrap();
    let mut policy = baseline.clone();
    policy.rules[0].status = "superseded".into();
    assert!(validate_policy(&policy, now().date()).is_err());
    let mut policy = baseline.clone();
    policy.rules[1].supersedes = vec![policy.rules[0].id.clone()];
    assert!(validate_policy(&policy, now().date()).is_err());
    let mut policy = baseline;
    policy.rules[0].status = "superseded".into();
    policy.rules[1].status = "superseded".into();
    policy.rules[0].supersedes = vec![policy.rules[1].id.clone()];
    policy.rules[1].supersedes = vec![policy.rules[0].id.clone()];
    assert!(
        validate_policy(&policy, now().date())
            .unwrap_err()
            .contains("cycle")
    );
}
#[test]
fn stale_manifest_cannot_remove_required_files() {
    let dir = fixture();
    let mut manifest = current_manifest(dir.path()).unwrap();
    manifest.documents.remove("AGENTS.md");
    write_json(&dir.path().join("policy/reading-manifest.json"), &manifest).unwrap();
    assert!(check_repo(dir.path(), now().date()).is_err());
}

#[test]
fn guide_build_failure_does_not_persist_an_earlier_generated_file() {
    let dir = fixture();
    let rule_path = dir.path().join("policy/rules.json");
    let mut register: serde_json::Value = read_json(&rule_path).unwrap();
    register["rules"][0]["title"] = serde_json::Value::String("Fictional changed title".into());
    write_json(&rule_path, &register).unwrap();
    fs::write(dir.path().join("policy.json"), "not valid JSON").unwrap();

    let rulebook_before = fs::read(dir.path().join("RULEBOOK.md")).unwrap();
    let guide_before = fs::read(dir.path().join("GUIDEBOOK.md")).unwrap();
    assert!(guide::build(dir.path()).is_err());
    let rulebook_after = fs::read(dir.path().join("RULEBOOK.md")).unwrap();
    let guide_after = fs::read(dir.path().join("GUIDEBOOK.md")).unwrap();
    assert!(
        rulebook_after == rulebook_before,
        "failed generation changed RULEBOOK.md"
    );
    assert!(
        guide_after == guide_before,
        "failed generation changed GUIDEBOOK.md"
    );
}

#[test]
fn guide_build_rejects_output_type_collisions_before_persisting_any_file() {
    let dir = fixture();
    let rule_path = dir.path().join("policy/rules.json");
    let mut register: serde_json::Value = read_json(&rule_path).unwrap();
    register["rules"][0]["title"] = serde_json::Value::String("Fictional changed title".into());
    write_json(&rule_path, &register).unwrap();
    let colliding_output = dir.path().join(".cursor/rules/justin-guidebook.mdc");
    fs::remove_file(&colliding_output).unwrap();
    fs::create_dir(&colliding_output).unwrap();

    let rulebook_before = fs::read(dir.path().join("RULEBOOK.md")).unwrap();
    assert!(guide::build(dir.path()).is_err());
    let rulebook_after = fs::read(dir.path().join("RULEBOOK.md")).unwrap();
    assert!(
        rulebook_after == rulebook_before,
        "output collision partially changed RULEBOOK.md"
    );
}

#[test]
fn broken_link_and_non_rust_source_are_rejected() {
    let dir = fixture();
    fs::write(
        dir.path().join("extra.md"),
        "# Extra\n[missing](absent.md)\n",
    )
    .unwrap();
    assert!(validate_links(dir.path()).is_err());
    fs::remove_file(dir.path().join("extra.md")).unwrap();
    for extension in ["py", "js", "sh", "c", "pl", "go"] {
        let path = dir.path().join(format!("implementation.{extension}"));
        fs::write(&path, "not permitted").unwrap();
        assert!(
            validate_links(dir.path()).is_err(),
            "Failed to reject {extension}"
        );
        fs::remove_file(path).unwrap();
    }
}
#[test]
fn malformed_or_unknown_schema_fields_fail_closed() {
    let dir = fixture();
    let audit = complete(dir.path());
    let path = dir.path().join("bad.json");
    fs::write(&path, "{truncated").unwrap();
    assert!(read_json::<Audit>(&path).is_err());
    let mut value = serde_json::to_value(audit).unwrap();
    value["waive_failures"] = true.into();
    write_json(&path, &value).unwrap();
    assert!(read_json::<Audit>(&path).is_err());
}
#[test]
fn cli_does_not_overwrite_receipts_or_write_them_in_checkout() {
    let dir = fixture();
    let private = tempfile::tempdir().unwrap();
    let output = private.path().join("receipt.json");
    let run = |output: &Path| {
        Command::new(env!("CARGO_BIN_EXE_toe-tickling"))
            .current_dir(dir.path())
            .arg("--root")
            .arg(dir.path())
            .args([
                "new-audit",
                "--task",
                "Fictional CLI validation task",
                "--output",
            ])
            .arg(output)
            .output()
            .unwrap()
    };
    assert!(run(&output).status.success());
    let original = fs::read(&output).unwrap();
    assert!(!run(&output).status.success());
    assert_eq!(original, fs::read(&output).unwrap());
    assert!(!run(&dir.path().join("receipt.json")).status.success());
    let result = Command::new(env!("CARGO_BIN_EXE_toe-tickling"))
        .current_dir(dir.path())
        .arg("--root")
        .arg(dir.path())
        .args(["check", "--audit"])
        .arg(&output)
        .output()
        .unwrap();
    assert!(!result.status.success());
}

#[test]
fn full_guide_and_adapters_cannot_drift() {
    let dir = fixture();
    fs::write(dir.path().join("CLAUDE.md"), "# Stale adapter\n").unwrap();
    assert!(guide::check(dir.path()).is_err());
    guide::build(dir.path()).unwrap();
    guide::check(dir.path()).unwrap();
    fs::write(dir.path().join("GUIDEBOOK.md"), "# Incomplete policy\n").unwrap();
    assert!(guide::check(dir.path()).is_err());
}

#[test]
fn removing_existing_rules_or_restoring_language_exception_fails() {
    let dir = fixture();
    let path = dir.path().join("rules/10-communication.md");
    let text = fs::read_to_string(&path)
        .unwrap()
        .replace("**COM-001**", "**COM-999**");
    fs::write(path, text).unwrap();
    assert!(guide::build(dir.path()).is_err());
    let dir = fixture();
    let path = dir.path().join("policy.json");
    let mut p: serde_json::Value = read_json(&path).unwrap();
    p["implementation_language"] = "Python".into();
    write_json(&path, &p).unwrap();
    assert!(guide::build(dir.path()).is_err());
}

#[test]
fn validation_failure_leaves_all_generated_outputs_unchanged() {
    let dir = fixture();
    let mut before: BTreeMap<_, _> = guide::outputs(dir.path())
        .unwrap()
        .keys()
        .map(|relative| {
            (
                relative.clone(),
                fs::read(dir.path().join(relative)).unwrap(),
            )
        })
        .collect();
    before.insert(
        "RULEBOOK.md".into(),
        fs::read(dir.path().join("RULEBOOK.md")).unwrap(),
    );

    let mut policy = load_policy(dir.path()).unwrap();
    policy.rules[0].id = "INVALID".into();
    write_json(&dir.path().join("policy/rules.json"), &policy).unwrap();

    assert!(guide::build(dir.path()).is_err());
    for (relative, expected) in before {
        assert_eq!(
            fs::read(dir.path().join(&relative)).unwrap(),
            expected,
            "validation failure changed generated output {relative}"
        );
    }
}

#[test]
fn build_cannot_silently_refresh_reading_receipts() {
    let dir = fixture();
    let mut policy = load_policy(dir.path()).unwrap();
    policy.rules[0]
        .requirement
        .push_str(" Added reviewed condition.");
    write_json(&dir.path().join("policy/rules.json"), &policy).unwrap();
    guide::build(dir.path()).unwrap();
    assert!(check_repo(dir.path(), now().date()).is_err());
}

#[test]
fn a_bold_prose_reference_cannot_replace_a_rule_declaration() {
    let dir = fixture();
    let path = dir.path().join("rules/60-instruction-audits.md");
    let text = fs::read_to_string(&path)
        .unwrap()
        .replace("- **AUD-001**", "Example **AUD-001**");
    fs::write(path, text).unwrap();
    assert!(guide::build(dir.path()).is_err());
}

#[test]
#[cfg(any(target_os = "linux", windows))]
fn adoption_cli_runs_from_an_unrelated_directory_and_path_with_spaces() {
    use sha2::Digest;
    use std::collections::BTreeSet;

    let source = fixture();
    let unrelated = tempfile::tempdir().unwrap();
    let target_root = tempfile::tempdir().unwrap();
    let target = target_root.path().join("project with spaces");
    fs::create_dir(&target).unwrap();
    let outside = target_root.path().join("outside sentinel.txt");
    fs::write(&outside, b"outside data must remain unchanged").unwrap();
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(&target)
            .status()
            .unwrap()
            .success()
    );
    let run = |apply: bool| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_toe-tickling"));
        command
            .current_dir(unrelated.path())
            .arg("--root")
            .arg(source.path())
            .arg("adopt")
            .arg(&target);
        if apply {
            command.arg("--apply");
        }
        command.output().unwrap()
    };
    assert!(run(false).status.success());
    assert!(!target.join("AGENTS.md").exists());
    let plan = adopt::plan(source.path(), &target).unwrap();
    let expected_changed: BTreeMap<_, _> = plan.files.clone();
    let applied = run(true);
    assert!(
        applied.status.success(),
        "adoption failed: {}",
        String::from_utf8_lossy(&applied.stderr)
    );
    let applied_json: serde_json::Value = serde_json::from_slice(&applied.stdout).unwrap();
    assert_eq!(applied_json["mode"], "applied");
    let changed: BTreeSet<_> = applied_json["changed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|path| path.as_str().unwrap().to_owned())
        .collect();
    let expected_changed_paths: BTreeSet<_> = expected_changed.keys().cloned().collect();
    assert_eq!(changed, expected_changed_paths);
    for (path, expected) in &expected_changed {
        assert_eq!(fs::read(target.join(path)).unwrap(), expected.as_bytes());
    }
    assert!(
        fs::read_to_string(target.join("AGENTS.md"))
            .unwrap()
            .contains("<!-- JUSTIN-GUIDEBOOK:BEGIN -->"),
        "Rust adoption did not install its managed instructions"
    );
    let installed_guide = fs::read(target.join(".ai-guidebook/GUIDEBOOK.md")).unwrap();
    let installed_lock: serde_json::Value =
        serde_json::from_slice(&fs::read(target.join(".ai-guidebook/policy-lock.json")).unwrap())
            .unwrap();
    assert_eq!(
        format!("{:x}", sha2::Sha256::digest(&installed_guide)),
        installed_lock["guidebook_sha256"].as_str().unwrap()
    );
    let first_install: BTreeMap<_, _> = expected_changed
        .keys()
        .map(|path| (path.clone(), fs::read(target.join(path)).unwrap()))
        .collect();
    let repeated = run(true);
    assert!(
        repeated.status.success(),
        "repeat adoption failed: {}",
        String::from_utf8_lossy(&repeated.stderr)
    );
    let repeated_json: serde_json::Value = serde_json::from_slice(&repeated.stdout).unwrap();
    assert_eq!(repeated_json["mode"], "applied");
    assert!(repeated_json["changed"].as_array().unwrap().is_empty());
    for (path, expected) in first_install {
        assert_eq!(fs::read(target.join(path)).unwrap(), expected);
    }
    assert_eq!(
        fs::read(&outside).unwrap(),
        b"outside data must remain unchanged"
    );
    let head = Command::new("git")
        .args(["rev-parse", "--verify", "HEAD"])
        .current_dir(&target)
        .output()
        .unwrap();
    assert!(!head.status.success(), "Adoption must not create commits");
    assert!(
        fs::read_dir(unrelated.path()).unwrap().next().is_none(),
        "adoption wrote into its unrelated launch directory"
    );
}

#[test]
#[cfg(target_os = "macos")]
fn public_mutations_remain_paused_on_macos() {
    let source = fixture();
    let scratch = fixture::tempdir();
    let target = scratch.path().join("target project");
    let outside = scratch.path().join("outside sentinel.txt");
    fs::create_dir(&target).unwrap();
    fs::write(&outside, b"outside data must remain unchanged").unwrap();
    assert!(clean_git(&target, &["init", "-q"]).status.success());

    let plan = adopt::plan(source.path(), &target).unwrap();
    let expected_pause = adopt::ensure_mutations_ready().unwrap_err();
    let error = adopt::apply(&plan).unwrap_err();

    assert_eq!(error, expected_pause);
    assert!(error.contains("paused"), "unexpected error: {error}");
    for path in [".ai-guidebook", "AGENTS.md", ".gitignore", "CLAUDE.md"] {
        assert!(!target.join(path).exists(), "paused apply created {path}");
    }
    assert!(!target.join(".git/.toe-tickling-adoption-v1.json").exists());
    assert_eq!(
        fs::read(&outside).unwrap(),
        b"outside data must remain unchanged"
    );
}

#[test]
fn audit_validation_uses_the_selected_checkout_under_git_redirects() {
    let source = fixture();
    let linked_sandbox = fixture::tempdir();
    let selected = linked_sandbox.path().join("selected-worktree");
    add_linked_worktree(source.path(), &selected);
    let audit = complete(&selected);
    let foreign = tempfile::tempdir().unwrap();
    commit_fixture(foreign.path(), "Fictional external repository");
    let output_dir = tempfile::tempdir().unwrap();
    let receipt_path = output_dir.path().join("receipt.json");
    write_json(&receipt_path, &audit).unwrap();

    let run = Command::new(env!("CARGO_BIN_EXE_toe-tickling"))
        .arg("--root")
        .arg(&selected)
        .arg("check")
        .arg("--audit")
        .arg(&receipt_path)
        .env("GIT_DIR", foreign.path().join(".git"))
        .env("GIT_WORK_TREE", &selected)
        .env("GIT_COMMON_DIR", foreign.path().join(".git"))
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );

    let alternate_index = Command::new(env!("CARGO_BIN_EXE_toe-tickling"))
        .arg("--root")
        .arg(&selected)
        .arg("check")
        .arg("--audit")
        .arg(&receipt_path)
        .env(
            "GIT_INDEX_FILE",
            foreign.path().join(".git/alternate-index"),
        )
        .output()
        .unwrap();
    let alternate_stderr = String::from_utf8_lossy(&alternate_index.stderr);
    assert!(
        !alternate_index.status.success(),
        "audit validation must fail closed for an alternate Git index"
    );
    assert!(
        alternate_stderr.contains("GIT_INDEX_FILE override"),
        "unexpected alternate-index result: {alternate_stderr}"
    );
}

fn copy_tracked_checkout(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    let listing = clean_git(source, &["ls-files", "-z"]);
    assert!(
        listing.status.success(),
        "cannot list tracked checkout files: {}",
        String::from_utf8_lossy(&listing.stderr)
    );

    for entry in listing
        .stdout
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
    {
        let relative = Path::new(std::str::from_utf8(entry).unwrap());
        assert!(
            !relative.is_absolute()
                && relative
                    .components()
                    .all(|component| matches!(component, std::path::Component::Normal(_))),
            "tracked checkout path must stay relative"
        );
        if relative
            .components()
            .any(|component| matches!(component.as_os_str().to_str(), Some(".git" | "target")))
        {
            continue;
        }

        let source_path = source.join(relative);
        let metadata = match fs::symlink_metadata(&source_path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => panic!("cannot inspect tracked source file: {error}"),
        };
        assert!(
            !metadata.file_type().is_symlink(),
            "tracked checkout copy refuses symlinks"
        );
        let destination_path = destination.join(relative);
        if metadata.is_dir() {
            fs::create_dir_all(destination_path).unwrap();
        } else {
            assert!(metadata.is_file(), "tracked checkout entry must be a file");
            fs::create_dir_all(destination_path.parent().unwrap()).unwrap();
            fs::copy(source_path, destination_path).unwrap();
        }
    }
}

fn generated_output_snapshot(root: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    let mut paths: Vec<_> = toe_tickling::guide::outputs(root)
        .unwrap()
        .into_keys()
        .collect();
    paths.push("RULEBOOK.md".to_owned());
    paths.sort();
    paths.dedup();

    paths
        .into_iter()
        .map(|relative| {
            let bytes = match fs::read(root.join(&relative)) {
                Ok(bytes) => Some(bytes),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(error) => panic!("cannot snapshot generated output {relative}: {error}"),
            };
            (relative, bytes)
        })
        .collect()
}

fn build_cli_for_checkout(root: &Path, target_directory: &Path) -> std::path::PathBuf {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let output = Command::new(cargo)
        .args(["build", "--locked", "--offline", "--bin", "toe-tickling"])
        .arg("--manifest-path")
        .arg(root.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(target_directory)
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "disposable CLI build failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let executable = target_directory
        .join("debug")
        .join(format!("toe-tickling{}", std::env::consts::EXE_SUFFIX));
    assert!(
        executable.is_file(),
        "disposable CLI binary was not created"
    );
    executable
}

#[test]
fn build_and_check_default_to_manifest_root_from_unrelated_directory() {
    let package_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let original_outputs = generated_output_snapshot(package_root);
    let temporary = fixture::tempdir();
    let checkout = temporary.path().join("checkout");
    let unrelated = temporary.path().join("unrelated");
    let target_directory = temporary.path().join("cargo-target");
    fs::create_dir_all(&unrelated).unwrap();
    copy_tracked_checkout(package_root, &checkout);

    // A stale generated file makes it observable that the default-root build
    // updates the disposable checkout rather than the developer's checkout.
    fs::write(checkout.join("RULEBOOK.md"), "stale disposable fixture\n").unwrap();
    let binary = build_cli_for_checkout(&checkout, &target_directory);

    let build = Command::new(&binary)
        .arg("build")
        .current_dir(&unrelated)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "build failed from an unrelated directory:\n{}\n{}",
        String::from_utf8_lossy(&build.stdout),
        String::from_utf8_lossy(&build.stderr)
    );
    assert!(
        !fs::read_to_string(checkout.join("RULEBOOK.md"))
            .unwrap()
            .contains("stale disposable fixture")
    );

    let check = Command::new(&binary)
        .arg("check")
        .current_dir(&unrelated)
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "check failed from an unrelated directory:\n{}\n{}",
        String::from_utf8_lossy(&check.stdout),
        String::from_utf8_lossy(&check.stderr)
    );

    let target = fixture::tempdir();
    assert!(clean_git(target.path(), &["init", "-q"]).status.success());
    let adoption = Command::new(&binary)
        .arg("adopt")
        .arg(target.path())
        .current_dir(&unrelated)
        .output()
        .unwrap();
    assert!(
        adoption.status.success(),
        "adopt failed from an unrelated directory:\n{}\n{}",
        String::from_utf8_lossy(&adoption.stdout),
        String::from_utf8_lossy(&adoption.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&adoption.stdout).unwrap();
    assert_eq!(report["mode"], "preview");
    assert!(!target.path().join(".ai-guidebook").exists());
    assert!(
        fs::read_dir(&unrelated).unwrap().next().is_none(),
        "commands must not create generated files in their launch directory"
    );
    assert_eq!(
        generated_output_snapshot(package_root),
        original_outputs,
        "default-root CLI commands must not rewrite generated files in the actual checkout"
    );
}
