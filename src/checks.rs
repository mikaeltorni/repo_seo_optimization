//! Runs every requested check group in report order.

use crate::agents::check_agents_tables;
use crate::cli::{project_root, Options};
use crate::external::{checkouts, inventory, stack};
use crate::logging::{Level, Logger};
use crate::registry::{check_registry, parse_registry, read_text, Registry};
use crate::scorecard::{check_scorecard, Patterns};
use std::path::{Path, PathBuf};

/// Check registry files and optionally compare checkout, stack and GitHub data.
///
/// Parameters: options - repository root and the optional comparisons.
/// Returns: the check failures, or a message when a required file is unreadable.
pub fn run_checks(options: &Options) -> Result<Vec<String>, String> {
    eprintln!("options={options:?}");
    let logger = Logger::from_environment(&project_root());
    let root = &options.repo_root;
    logger.record(Level::Debug, &format!("-> parse_registry root={root:?}"));
    let registry = parse_registry(&read_text(&root.join("repositories.yaml"))?);
    logger.record(
        Level::Info,
        &format!(
            "registry: {} entries, {} active public, {} active private",
            registry.repositories.len(),
            registry.active_public.len(),
            registry.active_private.len()
        ),
    );
    let mut problems = check_registry(root, &registry);
    logger.record(Level::Debug, &format!("<- check_registry returned {problems:?}"));
    if problems.is_empty() {
        if let Some(checkouts_root) = &options.checkouts_root {
            problems.extend(checkouts::check_public_checkouts(checkouts_root, &registry));
        }
        if let Some(manifest) = &options.stack_manifest {
            problems.extend(stack::check_stack_manifest(manifest, &registry, options.stack_reference.as_deref()));
        }
        if let Some(snapshot) = &options.github_inventory {
            problems.extend(inventory::check_github_inventory(snapshot, &registry));
        }
        logger.record(Level::Debug, &format!("<- external checks returned {problems:?}"));
    }
    let agents = check_agents_tables(root, &registry)?;
    logger.record(Level::Debug, &format!("<- check_agents_tables returned {agents:?}"));
    problems.extend(agents);
    problems.extend(check_all_scorecards(root, &registry, &logger)?);
    logger.record(Level::Info, &format!("checks finished with {} problem(s)", problems.len()));
    eprintln!("{problems:?}");
    Ok(problems)
}

/// Check every scorecard file against its registry entry.
///
/// Parameters: root - repository root; registry - parsed registry; logger - log destination.
/// Returns: the problems found, or a message when a scorecard is unreadable.
fn check_all_scorecards(root: &Path, registry: &Registry, logger: &Logger) -> Result<Vec<String>, String> {
    eprintln!("root={root:?}, registry=<registry>, logger=<logger>");
    let patterns = Patterns::new();
    let mut problems = Vec::new();
    for path in scorecard_files(&root.join("scorecards")) {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let entry = registry.repositories.iter().rev().find(|entry| entry.get("name") == Some(&*stem));
        if entry.is_none() {
            problems.push(format!("{name}: no repositories.yaml entry claims this scorecard"));
        }
        let canonical_url = entry.and_then(|entry| entry.get("canonical_url"));
        let found = check_scorecard(&patterns, &name, &read_text(&path)?, canonical_url);
        logger.record(Level::Debug, &format!("<- check_scorecard {name} returned {found:?}"));
        problems.extend(found);
    }
    eprintln!("{problems:?}");
    Ok(problems)
}

/// List the Markdown files in the scorecard directory in name order.
///
/// Parameters: directory - the `scorecards` directory.
/// Returns: the sorted paths, empty when the directory does not exist.
fn scorecard_files(directory: &Path) -> Vec<PathBuf> {
    eprintln!("directory={directory:?}");
    let mut files: Vec<PathBuf> = std::fs::read_dir(directory)
        .into_iter()
        .flatten()
        .flatten()
        .map(|item| item.path())
        .filter(|path| path.to_string_lossy().ends_with(".md"))
        .collect();
    files.sort();
    eprintln!("{files:?}");
    files
}
