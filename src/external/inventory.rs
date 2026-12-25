//! Comparison of a public GitHub inventory snapshot with the registry.

use super::json_list::{read_json_list, text_field};
use crate::pyformat::{quote_json, quote_optional};
use crate::registry::{Entry, Registry};
use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;

/// Compare a public GitHub inventory snapshot with the SEO registry.
///
/// Parameters: snapshot - GitHub repository JSON list; registry - validated registry.
/// Returns: the differences, or an empty list when public identities agree.
pub fn check_github_inventory(snapshot: &Path, registry: &Registry) -> Vec<String> {
    eprintln!("snapshot={snapshot:?}, registry=<registry>");
    let repositories = match read_json_list(snapshot, "GitHub inventory", "snapshot") {
        Ok(repositories) => repositories,
        Err(problem) => {
            eprintln!("{problem}");
            return vec![problem];
        }
    };
    let mut problems = Vec::new();
    let mut seen = HashSet::new();
    for (position, repository) in (1..).zip(&repositories) {
        match text_field(repository, "id") {
            None => problems.push(format!("entry {position} has an invalid id")),
            Some(id) if !seen.insert(id) => problems.push(format!("duplicate GitHub ID {id}")),
            Some(id) => problems.extend(check_repository(id, repository, registry)),
        }
    }
    for entry in registry.repositories.iter().filter(|entry| registry.is_active_public(entry)) {
        let id = entry.get("id").unwrap_or_default();
        if !seen.contains(id) {
            problems.push(format!("active public GitHub ID {id} is missing"));
        }
    }
    let problems = problems.into_iter().map(|problem| format!("GitHub inventory: {problem}")).collect();
    eprintln!("{problems:?}");
    problems
}

/// Validate one snapshot entry and compare it with the registry.
///
/// Parameters: id - its GitHub ID; repository - snapshot entry; registry - validated registry.
/// Returns: the problems found, without the check prefix.
fn check_repository(id: &str, repository: &Value, registry: &Registry) -> Vec<String> {
    eprintln!("id={id}, repository={repository}, registry=<registry>");
    let flag = |field: &str| repository.get(field).and_then(Value::as_bool);
    let branch = repository.get("defaultBranchRef").filter(|branch| text_field(branch, "name").is_some());
    let problems = if flag("isPrivate") != Some(false) {
        vec![format!("snapshot contains a private repository or invalid visibility for {id}")]
    } else if let (Some(archived), Some(fork)) = (flag("isArchived"), flag("isFork")) {
        match (branch, registry.by_id(id)) {
            (None, _) => vec![format!("{id} has invalid defaultBranchRef")],
            (Some(_), None) if archived => Vec::new(),
            (Some(_), None) => vec![format!("unregistered public GitHub ID {id}")],
            (Some(branch), Some(entry)) => compare_fields(id, repository, branch, (archived, fork), entry),
        }
    } else {
        vec![format!("{id} has invalid archive or fork state")]
    };
    eprintln!("{problems:?}");
    problems
}

/// Compare the observed GitHub fields with one registry entry.
///
/// Parameters: id - GitHub ID; repository - snapshot entry; branch - its default branch object;
///     state - archived and fork flags; entry - registry entry with the same ID.
/// Returns: one problem per differing field, without the check prefix.
fn compare_fields(id: &str, repository: &Value, branch: &Value, state: (bool, bool), entry: &Entry) -> Vec<String> {
    eprintln!("id={id}, repository={repository}, branch={branch}, state={state:?}, entry={entry:?}");
    let [visibility, archived, fork] =
        ["public".to_string(), state.0.to_string(), state.1.to_string()].map(Value::String);
    let observed = [
        ("name", repository.get("name")),
        ("full_name", repository.get("nameWithOwner")),
        ("canonical_url", repository.get("url")),
        ("default_branch", branch.get("name")),
        ("visibility", Some(&visibility)),
        ("archived", Some(&archived)),
        ("is_fork", Some(&fork)),
    ];
    let mut problems = Vec::new();
    for (field, value) in observed {
        let text = value.and_then(Value::as_str).filter(|text| !text.is_empty());
        if text.is_none() || text != entry.get(field) {
            problems.push(format!(
                "{id} {field} differs (GitHub {}, registry {})",
                quote_json(value),
                quote_optional(entry.get(field))
            ));
        }
    }
    eprintln!("{problems:?}");
    problems
}
