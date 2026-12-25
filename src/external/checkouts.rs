//! Checks of local checkouts and their Git remotes.

use crate::pyformat::quote;
use crate::registry::{Entry, Registry};
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;
use std::thread;

/// Checkouts examined at the same time.
const MAX_WORKERS: usize = 8;

/// Verify public checkout roots and their effective fetch and push destinations.
///
/// Parameters: checkouts_root - directory containing the checkouts; registry - validated registry.
/// Returns: the checkout problems, or an empty list when all checkouts agree.
pub fn check_public_checkouts(checkouts_root: &Path, registry: &Registry) -> Vec<String> {
    eprintln!("checkouts_root={checkouts_root:?}, registry=<registry>");
    let git = Command::new("git").arg("--version").output();
    if git.is_err_and(|error| error.kind() == ErrorKind::NotFound) {
        let problems = vec!["checkouts: Git is required for --checkouts-root".to_string()];
        eprintln!("{problems:?}");
        return problems;
    }
    let root = checkouts_root
        .canonicalize()
        .or_else(|_| std::path::absolute(checkouts_root))
        .unwrap_or_else(|_| checkouts_root.to_path_buf());
    let active: Vec<&Entry> =
        registry.repositories.iter().filter(|entry| registry.is_active_public(entry)).collect();
    let problems = check_concurrently(&root, &active);
    eprintln!("{problems:?}");
    problems
}

/// Check several repositories at once, because each one waits for Git.
///
/// Parameters: root - resolved directory containing the checkouts; entries - registry entries to check.
/// Returns: the problems in registry order.
fn check_concurrently(root: &Path, entries: &[&Entry]) -> Vec<String> {
    eprintln!("root={root:?}, entries={}", entries.len());
    let share = entries.len().div_ceil(MAX_WORKERS).max(1);
    let problems = thread::scope(|scope| {
        let workers: Vec<_> = entries
            .chunks(share)
            .map(|chunk| {
                scope.spawn(move || chunk.iter().filter_map(|entry| check_checkout(root, entry)).collect::<Vec<_>>())
            })
            .collect();
        workers.into_iter().flat_map(|worker| worker.join().expect("a checkout check stopped unexpectedly")).collect()
    });
    eprintln!("{problems:?}");
    problems
}

/// Check one repository's folder and remotes.
///
/// Parameters: root - resolved directory containing the checkouts; entry - registry entry.
/// Returns: the first problem found, if any.
fn check_checkout(root: &Path, entry: &Entry) -> Option<String> {
    eprintln!("root={root:?}, entry={entry:?}");
    let name = entry.name();
    let path = root.join(name);
    let canonical_url = entry.get("canonical_url").unwrap_or_default();
    let problem = if !is_checkout_name(name) {
        Some(format!("{} is not a valid GitHub checkout name", quote(name)))
    } else if path.is_symlink() {
        Some(format!("{name} is a symlink"))
    } else if !path.is_dir() {
        Some(format!("{name} checkout is missing at {}", path.display()))
    } else if git_output(&path, &["rev-parse", "--show-toplevel"])
        .is_none_or(|top| Path::new(top.trim_end_matches('\n')) != path)
    {
        Some(format!("{name} is not a Git checkout root"))
    } else if !remotes_match(&path, entry, &["remote", "get-url", "--all", "origin"]) {
        Some(format!("{name} origin does not match {canonical_url}"))
    } else if !remotes_match(&path, entry, &["remote", "get-url", "--push", "--all", "origin"]) {
        Some(format!("{name} origin push URL does not match {canonical_url}"))
    } else {
        None
    };
    let problem = problem.map(|text| format!("checkouts: {text}"));
    eprintln!("{problem:?}");
    problem
}

/// Accept only names that GitHub allows and that stay inside the checkouts directory.
///
/// Parameters: name - repository name.
/// Returns: true when the name is safe to use as a folder name.
fn is_checkout_name(name: &str) -> bool {
    eprintln!("name={name}");
    let valid = !["", ".", ".."].contains(&name)
        && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"_.-".contains(&byte));
    eprintln!("{valid}");
    valid
}

/// Check that every URL a Git command lists points at the registered repository.
///
/// Parameters: path - checkout; entry - registry entry; arguments - Git command that lists URLs.
/// Returns: true when there is at least one URL and all of them match.
fn remotes_match(path: &Path, entry: &Entry, arguments: &[&str]) -> bool {
    eprintln!("path={path:?}, entry={}, arguments={arguments:?}", entry.name());
    let full_name = entry.get("full_name").unwrap_or_default();
    let accepted = [
        entry.get("canonical_url").unwrap_or_default().to_string(),
        format!("git@github.com:{full_name}"),
        format!("ssh://git@github.com/{full_name}"),
    ];
    let urls = git_output(path, arguments).unwrap_or_default();
    let matches = !urls.is_empty()
        && urls.lines().all(|url| accepted.iter().any(|known| known == url.strip_suffix(".git").unwrap_or(url)));
    eprintln!("{matches}");
    matches
}

/// Run a read-only Git command in one checkout. Output is not printed: a URL can hold a password.
///
/// Parameters: path - checkout; arguments - Git arguments after `-C path`.
/// Returns: stdout, or `None` when Git fails.
fn git_output(path: &Path, arguments: &[&str]) -> Option<String> {
    eprintln!("path={path:?}, arguments={arguments:?}");
    let output = Command::new("git").arg("-C").arg(path).args(arguments).output().ok()?;
    eprintln!("{}", output.status);
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}
