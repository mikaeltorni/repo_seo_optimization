//! Checks that the `AGENTS.md` tables mirror the registry lists.

use crate::pyformat::quote_list;
use crate::registry::{read_text, Registry};
use regex::Regex;
use std::path::Path;

/// Check the public and the private `AGENTS.md` table.
///
/// Parameters: root - directory containing `AGENTS.md`; registry - parsed registry.
/// Returns: the problems found, or a message when the file is unreadable.
pub fn check_agents_tables(root: &Path, registry: &Registry) -> Result<Vec<String>, String> {
    eprintln!("root={root:?}, registry=<registry>");
    let path = root.join("AGENTS.md");
    let text = if path.is_file() { Some(read_text(&path)?) } else { None };
    let mut problems = Vec::new();
    for (heading, missing_label, table_label, expected) in [
        (
            "## Active public repositories at initialization",
            "active repository",
            "active public",
            &registry.active_public,
        ),
        (
            "## Active private repositories by explicit request",
            "active private repository",
            "active private",
            &registry.active_private,
        ),
    ] {
        let Some(text) = &text else {
            problems.push("AGENTS.md is missing".into());
            continue;
        };
        match table_names(text, heading) {
            None => problems.push(format!("AGENTS.md: could not locate the {missing_label} table")),
            Some(listed) if listed != *expected => problems.push(format!(
                "AGENTS.md: {table_label} table {} does not mirror repositories.yaml {}",
                quote_list(&listed),
                quote_list(expected)
            )),
            Some(_) => {}
        }
    }
    eprintln!("{problems:?}");
    Ok(problems)
}

/// Read the backticked names in the first column of one section's table.
///
/// Parameters: text - contents of `AGENTS.md`; heading - section heading.
/// Returns: the names in order, or `None` when the section or the one after it is missing.
fn table_names(text: &str, heading: &str) -> Option<Vec<String>> {
    eprintln!("text={} bytes, heading={heading}", text.len());
    let body = &text[text.find(heading)? + heading.len()..];
    let section = &body[..body.find("##")?];
    let row = Regex::new(r"(?m)^\|\s*`([^`]+)`\s*\|").expect("valid pattern");
    let names = row.captures_iter(section).map(|found| found[1].to_string()).collect();
    eprintln!("{names:?}");
    Some(names)
}
