//! Verify the SEO registry and every scorecard before a round is committed.
//!
//! Stdout carries only the documented report; diagnostics go to stderr.

mod agents;
mod checks;
mod cli;
mod external;
mod logging;
mod pyformat;
mod registry;
mod scorecard;

use cli::{Options, Request};
use std::process::ExitCode;

/// Run the requested verification and report its exit status.
///
/// Parameters: none.
/// Returns: 0 on success, 1 when a check fails or a file is unreadable, 2 on wrong usage.
fn main() -> ExitCode {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    eprintln!("arguments={arguments:?}");
    let code = match cli::parse_arguments(&arguments) {
        Ok(Request::Help) => {
            print!("{}\n{}", cli::USAGE, cli::HELP);
            0
        }
        Ok(Request::Check(options)) => match checks::run_checks(&options) {
            Ok(problems) => report(&options, &problems),
            Err(error) => {
                eprintln!("check_scorecards.py: error: {error}");
                1
            }
        },
        Err(error) => {
            eprint!("{}", cli::USAGE);
            eprintln!("check_scorecards.py: error: {error}");
            2
        }
    };
    eprintln!("{code}");
    ExitCode::from(code)
}

/// Print the check result on stdout.
///
/// Parameters: options - the checks that were requested; problems - the failures found.
/// Returns: exit status 0 without problems, otherwise 1.
fn report(options: &Options, problems: &[String]) -> u8 {
    eprintln!("options={options:?}, problems={problems:?}");
    if !problems.is_empty() {
        println!("FAIL: {} problem(s)", problems.len());
        for problem in problems {
            println!("  - {problem}");
        }
        eprintln!("1");
        return 1;
    }
    println!("OK: registry, active AGENTS.md tables, and every scorecard are consistent");
    let optional = [
        (&options.checkouts_root, "active public checkout paths and GitHub origins match the registry"),
        (&options.stack_manifest, "MT Stack manifest entries match the registry"),
        (&options.stack_reference, "MT Stack membership matches the reference"),
        (&options.github_inventory, "GitHub public inventory matches the registry"),
    ];
    for (requested, message) in optional {
        if requested.is_some() {
            println!("OK: {message}");
        }
    }
    eprintln!("0");
    0
}
