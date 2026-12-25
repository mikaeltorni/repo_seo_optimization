//! Reading and checking `repositories.yaml`.

use crate::pyformat::quote_list;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const REQUIRED_KEYS: [&str; 8] = [
    "id",
    "name",
    "full_name",
    "visibility",
    "archived",
    "scorecard",
    "canonical_url",
    "continuous_seo_review",
];

/// One repository's keys and values, all kept as text.
#[derive(Debug, Default)]
pub struct Entry(HashMap<String, String>);

impl Entry {
    /// Look up one value. It prints nothing, because every check calls it many times.
    ///
    /// Parameters: self - the entry; key - the registry key.
    /// Returns: the value when the key is present.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }

    /// Return the repository name, or a placeholder. It prints nothing, like `get`.
    ///
    /// Parameters: self - the entry.
    /// Returns: the display name.
    pub fn name(&self) -> &str {
        self.get("name").unwrap_or("<unnamed>")
    }
}

/// The parsed registry file.
#[derive(Debug, Default)]
pub struct Registry {
    pub active_public: Vec<String>,
    pub active_private: Vec<String>,
    pub active_private_declared: bool,
    pub repositories: Vec<Entry>,
}

impl Registry {
    /// Tell whether an entry is on the active public list.
    ///
    /// Parameters: self - the registry; entry - one of its entries.
    /// Returns: true when the name is listed.
    pub fn is_active_public(&self, entry: &Entry) -> bool {
        eprintln!("self=<registry>, entry={}", entry.name());
        let active = self.active_public.iter().any(|name| name == entry.name());
        eprintln!("{active}");
        active
    }

    /// Find the entry that holds one GitHub ID; the last one wins.
    ///
    /// Parameters: self - the registry; github_id - immutable GitHub ID.
    /// Returns: the entry when it is registered.
    pub fn by_id(&self, github_id: &str) -> Option<&Entry> {
        eprintln!("self=<registry>, github_id={github_id}");
        let entry = self.repositories.iter().rev().find(|entry| entry.get("id") == Some(github_id));
        eprintln!("{entry:?}");
        entry
    }
}

/// The part of the registry file being read.
#[derive(Clone, Copy)]
enum Section {
    Other,
    Public,
    Private,
    Repositories,
}

/// Read a UTF-8 text file and normalize its line endings.
///
/// Parameters: path - the file to read.
/// Returns: the text, or a message that names the file.
pub fn read_text(path: &Path) -> Result<String, String> {
    eprintln!("path={path:?}");
    let text = fs::read_to_string(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    eprintln!("{} bytes", text.len());
    Ok(text.replace("\r\n", "\n"))
}

/// Parse the flat registry layout: scalar keys, two name lists and the repository entries.
///
/// Parameters: text - contents of `repositories.yaml`.
/// Returns: the parsed registry.
pub fn parse_registry(text: &str) -> Registry {
    eprintln!("text={} bytes", text.len());
    let mut registry = Registry::default();
    let mut section = Section::Other;
    for line in text.lines() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        if line.starts_with("active_public_repositories:") {
            section = Section::Public;
        } else if line.starts_with("active_private_repositories:") {
            section = Section::Private;
            registry.active_private_declared = true;
        } else if line.starts_with("repositories:") {
            section = Section::Repositories;
        } else if !line.starts_with(' ') && line.trim_end().ends_with(':') {
            section = Section::Other;
        } else {
            read_section_line(&mut registry, section, line);
        }
    }
    eprintln!("{registry:?}");
    registry
}

/// Add one line inside a section to the registry.
///
/// Parameters: registry - the registry being built; section - current section; line - raw line.
/// Returns: None.
fn read_section_line(registry: &mut Registry, section: Section, line: &str) {
    eprintln!("registry=<partial>, line={line}");
    let item = line.strip_prefix("  - ");
    match (section, item) {
        (Section::Public, Some(name)) => registry.active_public.push(name.trim().into()),
        (Section::Private, Some(name)) => registry.active_private.push(name.trim().into()),
        (Section::Repositories, _) => {
            if item.is_some() {
                registry.repositories.push(Entry::default());
            }
            let pair = item.unwrap_or(line).split_once(':');
            if let (Some(entry), Some((key, value))) = (registry.repositories.last_mut(), pair) {
                entry.0.insert(key.trim().into(), value.trim().into());
            }
        }
        _ => {}
    }
    eprintln!("None");
}

/// Check repository identities, active lists, and scorecard paths.
///
/// Parameters: root - repository root containing scorecards; registry - parsed registry.
/// Returns: the registry problems, or an empty list when the registry is consistent.
pub fn check_registry(root: &Path, registry: &Registry) -> Vec<String> {
    eprintln!("root={root:?}, registry={registry:?}");
    let mut problems = Vec::new();
    let mut expected_public = Vec::new();
    let mut expected_private = Vec::new();
    let mut names_by_id: HashMap<&str, &str> = HashMap::new();
    if !registry.active_private_declared {
        problems.push("registry: active_private_repositories list is missing".into());
    }
    for entry in &registry.repositories {
        let name = entry.name();
        for key in REQUIRED_KEYS {
            if entry.get(key).is_none() {
                problems.push(format!("registry: {name} is missing required key '{key}'"));
            }
        }
        if let Some(github_id) = entry.get("id").filter(|id| !id.is_empty()) {
            match names_by_id.get(github_id) {
                Some(first) => {
                    problems.push(format!("registry: duplicate GitHub ID {github_id} for {first} and {name}"));
                }
                None => {
                    names_by_id.insert(github_id, name);
                }
            }
        }
        problems.extend(check_entry_paths(root, entry));

        let reviewed = entry.get("continuous_seo_review") == Some("true");
        if !reviewed {
            if entry.get("inactive_reason").is_none() {
                problems.push(format!("registry: inactive repository {name} has no inactive_reason"));
            }
        } else if entry.get("archived") != Some("false") {
            problems.push(format!("registry: archived repository {name} cannot receive continuous SEO review"));
        } else {
            match entry.get("visibility") {
                Some("public") => expected_public.push(name.to_string()),
                Some("private") => expected_private.push(name.to_string()),
                _ => problems.push(format!("registry: active repository {name} has unsupported visibility")),
            }
        }
    }
    for (visibility, listed, expected) in [
        ("public", &registry.active_public, &expected_public),
        ("private", &registry.active_private, &expected_private),
    ] {
        if listed != expected {
            problems.push(format!(
                "registry: active_{visibility}_repositories {} does not match the {visibility}, non-archived, \
                 continuously reviewed entries {}",
                quote_list(listed),
                quote_list(expected)
            ));
        }
    }
    eprintln!("{problems:?}");
    problems
}

/// Check that one entry's full name, canonical URL and scorecard path agree with its name.
///
/// Parameters: root - repository root containing scorecards; entry - registry entry.
/// Returns: the problems found.
fn check_entry_paths(root: &Path, entry: &Entry) -> Vec<String> {
    eprintln!("root={root:?}, entry={entry:?}");
    let mut problems = Vec::new();
    let name = entry.name();
    if let Some(full_name) = entry.get("full_name").filter(|value| !value.is_empty()) {
        let matches = full_name.split_once('/').is_some_and(|(owner, repository)| {
            !owner.is_empty() && !owner.contains(char::is_whitespace) && repository == name
        });
        if !matches {
            problems.push(format!("registry: {name} full_name {full_name} does not match the repository name"));
        }
        if let Some(url) = entry.get("canonical_url").filter(|value| !value.is_empty()) {
            if url != format!("https://github.com/{full_name}") {
                problems.push(format!("registry: {name} canonical URL {url} does not match {full_name}"));
            }
        }
    }
    if let Some(scorecard) = entry.get("scorecard").filter(|value| !value.is_empty()) {
        if !root.join(scorecard).is_file() {
            problems.push(format!("registry: {name} points at missing scorecard {scorecard}"));
        }
        if scorecard != format!("scorecards/{name}.md") {
            problems.push(format!("registry: {name} scorecard path {scorecard} does not match its current name"));
        }
    }
    eprintln!("{problems:?}");
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Read both active lists and the entries, ignoring comments and unrelated keys.
    ///
    /// Parameters: none.
    /// Returns: None.
    #[test]
    fn parses_entries_and_active_lists() {
        eprintln!("parameters=none");
        let registry = parse_registry(
            "owner: x\n# note\nactive_public_repositories:\n  - alpha\nactive_private_repositories:\n\n\
             repositories:\n  - id: A\n    name: alpha\n    url: https://x/y\n  - id: B\n    name: beta\n    archived: true\n",
        );
        assert_eq!(registry.active_public, ["alpha"]);
        assert!(registry.active_private.is_empty() && registry.active_private_declared);
        let names: Vec<&str> = registry.repositories.iter().map(Entry::name).collect();
        assert_eq!(names, ["alpha", "beta"]);
        assert_eq!(registry.repositories[0].get("url"), Some("https://x/y"));
        assert_eq!(registry.repositories[1].get("archived"), Some("true"));
        eprintln!("None");
    }
}
