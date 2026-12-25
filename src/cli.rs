//! Command-line options of the checker.

use std::ffi::OsString;
use std::path::PathBuf;

pub const USAGE: &str = "\
usage: check_scorecards.py [-h] [--repo-root REPO_ROOT]
                           [--checkouts-root CHECKOUTS_ROOT]
                           [--stack-manifest STACK_MANIFEST]
                           [--github-inventory GITHUB_INVENTORY]
                           [--stack-reference STACK_REFERENCE]
";

pub const HELP: &str = "\
Verify the SEO registry and scorecards.

options:
  -h, --help            show this help message and exit
  --repo-root REPO_ROOT
                        Path to the seo_optimization repository root (default:
                        this script's repository).
  --checkouts-root CHECKOUTS_ROOT
                        Also check physical paths and effective GitHub fetch
                        and push destinations for active public checkouts.
  --stack-manifest STACK_MANIFEST
                        Also compare the specified MT Stack repositories.json
                        with the SEO registry by GitHub ID.
  --github-inventory GITHUB_INVENTORY
                        Also compare a public GitHub repository JSON snapshot
                        with the registry by GitHub ID.
  --stack-reference STACK_REFERENCE
                        Require --stack-manifest to contain the same GitHub
                        IDs as this reference manifest.
";

const FLAGS: [&str; 6] = [
    "--help",
    "--repo-root",
    "--checkouts-root",
    "--stack-manifest",
    "--github-inventory",
    "--stack-reference",
];

/// The checks requested on the command line.
#[derive(Debug)]
pub struct Options {
    pub repo_root: PathBuf,
    pub checkouts_root: Option<PathBuf>,
    pub stack_manifest: Option<PathBuf>,
    pub github_inventory: Option<PathBuf>,
    pub stack_reference: Option<PathBuf>,
}

/// What the user asked the program to do.
#[derive(Debug)]
pub enum Request {
    Help,
    Check(Options),
}

/// Find the project folder that holds the launcher, the registry and `.log`.
///
/// Parameters: none.
/// Returns: the folder set by the launcher, or the current directory.
pub fn project_root() -> PathBuf {
    eprintln!("parameters=none");
    let root = std::env::var_os("SEO_PROJECT_ROOT").map_or_else(|| PathBuf::from("."), PathBuf::from);
    eprintln!("{root:?}");
    root
}

/// Parse the command line, accepting `--flag value`, `--flag=value` and unique prefixes.
///
/// Parameters: arguments - the arguments after the program name.
/// Returns: the request, or a usage error message.
pub fn parse_arguments(arguments: &[OsString]) -> Result<Request, String> {
    eprintln!("arguments={arguments:?}");
    let mut values: [Option<PathBuf>; 6] = Default::default();
    let mut unrecognized = Vec::new();
    let mut remaining = arguments.iter();
    while let Some(argument) = remaining.next() {
        let text = argument.to_string_lossy();
        let (name, inline) = match text.split_once('=') {
            Some((name, value)) => (name, Some(value)),
            None => (&*text, None),
        };
        let Some(index) = find_flag(name)? else {
            unrecognized.push(text.into_owned());
            continue;
        };
        if index == 0 {
            if inline.is_some() {
                return Err("argument -h/--help: ignored explicit argument".into());
            }
            return Ok(Request::Help);
        }
        let value = match inline {
            Some(value) => Some(PathBuf::from(value)),
            None => remaining
                .next()
                .filter(|value| *value == "-" || !value.to_string_lossy().starts_with('-'))
                .map(PathBuf::from),
        };
        values[index] = Some(value.ok_or(format!("argument {}: expected one argument", FLAGS[index]))?);
    }
    if !unrecognized.is_empty() {
        return Err(format!("unrecognized arguments: {}", unrecognized.join(" ")));
    }
    let [_, repo_root, checkouts_root, stack_manifest, github_inventory, stack_reference] = values;
    if stack_reference.is_some() && stack_manifest.is_none() {
        return Err("--stack-reference requires --stack-manifest".into());
    }
    let request = Request::Check(Options {
        repo_root: repo_root.unwrap_or_else(project_root),
        checkouts_root,
        stack_manifest,
        github_inventory,
        stack_reference,
    });
    eprintln!("{request:?}");
    Ok(request)
}

/// Resolve one flag name or unambiguous prefix.
///
/// Parameters: name - the text before any `=`.
/// Returns: the index in `FLAGS`, `None` for an unknown argument, or an ambiguity error.
fn find_flag(name: &str) -> Result<Option<usize>, String> {
    eprintln!("name={name}");
    let index = if name == "-h" {
        Some(0)
    } else if name.len() > 2 && name.starts_with("--") {
        let matches: Vec<usize> = (0..FLAGS.len()).filter(|index| FLAGS[*index].starts_with(name)).collect();
        if matches.len() > 1 && !FLAGS.contains(&name) {
            let names: Vec<&str> = matches.iter().map(|index| FLAGS[*index]).collect();
            return Err(format!("ambiguous option: {name} could match {}", names.join(", ")));
        }
        matches.first().copied()
    } else {
        None
    };
    eprintln!("{index:?}");
    Ok(index)
}
