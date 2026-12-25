//! Behavior of `scripts/check_scorecards.py` and the log settings it carries.

use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

/// Run the copied launcher from another folder with a restricted `PATH`.
///
/// Parameters: root - copied project; arguments - checker arguments.
/// Returns: the finished process.
fn launch(root: &Path, arguments: &[&str]) -> Output {
    eprintln!("root={root:?}, arguments={arguments:?}");
    let output = Command::new(root.join("bin/python3"))
        .arg(root.join("scripts/check_scorecards.py"))
        .args(arguments)
        .current_dir("/")
        .env("PATH", root.join("bin"))
        .env("SEO_LOG_LEVEL", "debug")
        .env("SEO_LOG_FILE", "1")
        .output()
        .expect("launcher starts");
    eprintln!("{output:?}");
    output
}

/// Build only when needed, explain a missing Rust, and check the launcher's own project.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn launcher_builds_once_and_checks_its_own_project() {
    eprintln!("parameters=none");
    let source = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = TempDir::new().expect("temporary directory");
    let root = folder.path().canonicalize().expect("resolved path");
    for name in ["bin", "scripts", "src", "scorecards"] {
        fs::create_dir(root.join(name)).expect("folder");
    }
    for name in ["Cargo.toml", "Cargo.lock", "src/main.rs", "scripts/check_scorecards.py"] {
        fs::copy(source.join(name), root.join(name)).expect("project file");
    }
    fs::write(root.join("AGENTS.md"), "").expect("AGENTS.md");
    fs::write(root.join("repositories.yaml"), "active_private_repositories:\n").expect("registry");
    symlink("/usr/bin/python3", root.join("bin/python3")).expect("python3");

    let missing = launch(&root, &[]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(missing.stdout.is_empty());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("Install it from https://rustup.rs/"));

    // The stand-in counts builds and installs the binary under test.
    let cargo = root.join("bin/cargo");
    let script = format!(
        "#!/bin/sh\nPATH=/usr/bin:/bin\necho build >> builds\necho cargo output\nmkdir -p target/release\ncp '{}' target/release/check-scorecards\n",
        env!("CARGO_BIN_EXE_check-scorecards")
    );
    fs::write(&cargo, script).expect("cargo stand-in");
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).expect("executable");
    for _ in 0..2 {
        let output = launch(&root, &[]);
        let report = String::from_utf8_lossy(&output.stdout);
        assert_eq!(output.status.code(), Some(1), "{report}");
        assert!(report.starts_with("FAIL: 2 problem(s)\n  - AGENTS.md: could not locate"), "{report}");
    }
    assert_eq!(fs::read_to_string(root.join("builds")).expect("build count"), "build\n");
    let log = fs::read_to_string(root.join(".log/seo_optimization.log")).expect("log file");
    assert!(log.contains("INFO    seo.check_scorecards: checks finished with 2 problem(s)"), "{log}");
    assert!(log.contains("DEBUG   seo.check_scorecards: "), "{log}");
    assert_eq!(launch(&root, &["--bogus"]).status.code(), Some(2));
    eprintln!("None");
}
