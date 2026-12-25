//! Comparison of an MT Stack manifest with the registry.

use super::json_list::{read_json_list, text_field};
use crate::pyformat::quote_optional;
use crate::registry::{Entry, Registry};
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

/// Manifest fields and the registry keys they must equal.
const FIELDS: [(&str, &str); 4] = [
    ("name", "name"),
    ("source", "canonical_url"),
    ("branch", "default_branch"),
    ("visibility", "visibility"),
];

/// One manifest entry with a valid, unique GitHub ID.
#[derive(Debug)]
struct Component {
    github_id: String,
    position: usize,
    data: Value,
}

/// Compare MT Stack component identities and optionally check membership parity.
///
/// Parameters: manifest - MT Stack JSON file; registry - validated registry;
///     reference - optional manifest whose GitHub IDs define the expected membership.
/// Returns: the differences, or an empty list when the requested checks agree.
pub fn check_stack_manifest(manifest: &Path, registry: &Registry, reference: Option<&Path>) -> Vec<String> {
    eprintln!("manifest={manifest:?}, registry=<registry>, reference={reference:?}");
    let (components, mut problems) = read_stack_components(manifest, "MT Stack");
    for component in &components {
        let github_id = &component.github_id;
        match registry.by_id(github_id) {
            None => problems.push(format!(
                "MT Stack: unknown GitHub ID {github_id} at entry {}",
                component.position
            )),
            Some(entry) if !registry.is_active_public(entry) => {
                problems.push(format!("MT Stack: GitHub ID {github_id} is not active and public"));
            }
            Some(entry) => problems.extend(check_component(&component.data, entry)),
        }
    }
    if let Some(reference) = reference.filter(|_| problems.is_empty()) {
        problems = check_membership(&components, reference);
    }
    eprintln!("{problems:?}");
    problems
}

/// Compare one component's fields with its registry entry.
///
/// Parameters: component - manifest entry; entry - registry entry with the same GitHub ID.
/// Returns: one problem per differing field.
fn check_component(component: &Value, entry: &Entry) -> Vec<String> {
    eprintln!("component={component}, entry={entry:?}");
    let mut problems = Vec::new();
    for (member_field, registry_field) in FIELDS {
        let mut actual = text_field(component, member_field);
        if member_field == "source" {
            actual = actual.map(|url| url.strip_suffix(".git").unwrap_or(url));
        }
        let expected = entry.get(registry_field);
        if actual.is_none() || actual != expected {
            problems.push(format!(
                "MT Stack: {} {member_field} does not match the registry (expected {})",
                entry.name(),
                quote_optional(expected)
            ));
        }
    }
    eprintln!("{problems:?}");
    problems
}

/// Compare the manifest's GitHub IDs with a reference manifest.
///
/// Parameters: components - valid manifest entries; reference - reference JSON file.
/// Returns: input problems, or the missing and unexpected IDs.
fn check_membership(components: &[Component], reference: &Path) -> Vec<String> {
    eprintln!("components={components:?}, reference={reference:?}");
    let (expected, mut problems) = read_stack_components(reference, "MT Stack reference");
    if problems.is_empty() {
        let current: BTreeSet<&str> = components.iter().map(|item| item.github_id.as_str()).collect();
        let expected: BTreeSet<&str> = expected.iter().map(|item| item.github_id.as_str()).collect();
        for (kind, ids) in [("missing", expected.difference(&current)), ("unexpected", current.difference(&expected))] {
            problems.extend(ids.map(|id| format!("MT Stack membership: {kind} GitHub ID {id}")));
        }
    }
    eprintln!("{problems:?}");
    problems
}

/// Read manifest entries and keep those with valid, unique identities.
///
/// Parameters: manifest - MT Stack JSON file; label - label for diagnostics.
/// Returns: the valid components in file order, plus input problems.
fn read_stack_components(manifest: &Path, label: &str) -> (Vec<Component>, Vec<String>) {
    eprintln!("manifest={manifest:?}, label={label}");
    let mut components: Vec<Component> = Vec::new();
    let mut problems = Vec::new();
    let entries = read_json_list(manifest, label, "manifest").unwrap_or_else(|problem| {
        problems.push(problem);
        Vec::new()
    });
    for (position, data) in (1..).zip(entries) {
        match text_field(&data, "github_id").map(str::to_string) {
            None => problems.push(format!("{label}: entry {position} has an invalid github_id")),
            Some(github_id) if components.iter().any(|known| known.github_id == github_id) => {
                problems.push(format!("{label}: duplicate GitHub ID {github_id} at entry {position}"));
            }
            Some(github_id) => components.push(Component { github_id, position, data }),
        }
    }
    eprintln!("{components:?}, {problems:?}");
    (components, problems)
}
