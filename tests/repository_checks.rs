//! Registry, AGENTS.md, scorecard and command-line behavior.

#[allow(dead_code)] // Each test file uses only some of the shared helpers.
mod fixture;

use fixture::{edit, scorecard, Fixture, AGENTS, REGISTRY};
use std::fs;

/// Return the registry with beta active and private.
///
/// Parameters: none.
/// Returns: the registry text.
fn private_registry() -> String {
    eprintln!("parameters=none");
    let text = edit(REGISTRY, "active_private_repositories:\n", "active_private_repositories:\n  - beta\n");
    let text = edit(&text, "visibility: public\n    archived: true", "visibility: private\n    archived: false");
    let text = edit(
        &text,
        "continuous_seo_review: false\n    inactive_reason: archived repository; retained for history",
        "continuous_seo_review: true",
    );
    eprintln!("{text}");
    text
}

/// Return AGENTS.md with one private table row.
///
/// Parameters: name - repository in the row.
/// Returns: the file text.
fn private_agents(name: &str) -> String {
    eprintln!("name={name}");
    let row = format!("| `{name}` | `main` | `scorecards/{name}.md` |\n\n## Scorecard ownership");
    let text = edit(AGENTS, "\n## Scorecard ownership", &row);
    eprintln!("{text}");
    text
}

/// Accept a healthy public repository and an opted-in private one.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn healthy_repositories_pass() {
    eprintln!("parameters=none");
    let fixture = Fixture::new();
    let output = fixture.check(&[]);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "OK: registry, active AGENTS.md tables, and every scorecard are consistent\n"
    );
    fixture.write("repositories.yaml", &private_registry());
    fixture.write("AGENTS.md", &private_agents("beta"));
    fixture.expect(&[], 0, "OK: registry");
    eprintln!("None");
}

/// Report each kind of registry and AGENTS.md defect.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn registry_and_table_defects_are_reported() {
    eprintln!("parameters=none");
    let beta = &REGISTRY[REGISTRY.find("  - id: R_beta").expect("beta entry")..];
    let public = AGENTS.to_string();
    let table_row = "| `alpha` | `main` | `scorecards/alpha.md` |\n";
    let cases = [
        (edit(REGISTRY, "id: R_beta", "id: R_alpha"), public.clone(), "duplicate GitHub ID R_alpha for alpha and beta"),
        (format!("{REGISTRY}{beta}"), public.clone(), "duplicate GitHub ID R_beta"),
        (
            edit(REGISTRY, "full_name: mikaeltorni/alpha", "full_name: mikaeltorni/old-alpha"),
            public.clone(),
            "full_name mikaeltorni/old-alpha does not match",
        ),
        (
            edit(REGISTRY, "canonical_url: https://github.com/mikaeltorni/alpha", "canonical_url: https://github.com/mikaeltorni/old-alpha"),
            public.clone(),
            "canonical URL https://github.com/mikaeltorni/old-alpha does not match",
        ),
        (edit(REGISTRY, "    visibility: public\n    archived: true\n", "    archived: true\n"), public.clone(), "beta is missing required key 'visibility'"),
        (edit(REGISTRY, "scorecard: scorecards/beta.md", "scorecard: scorecards/alpha.md"), public.clone(), "scorecard path scorecards/alpha.md does not match"),
        (edit(REGISTRY, "archived: false", "archived: true"), public.clone(), "archived repository alpha cannot receive"),
        (edit(REGISTRY, "visibility: public\n    archived: false", "visibility: other\n    archived: false"), public.clone(), "alpha has unsupported visibility"),
        (edit(REGISTRY, "active_private_repositories:\n\n", ""), public.clone(), "active_private_repositories list is missing"),
        (edit(&private_registry(), "active_private_repositories:\n  - beta\n", "active_private_repositories:\n"), private_agents("beta"), "active_private_repositories [] does not match"),
        (private_registry(), private_agents("gamma"), "active private table ['gamma'] does not mirror repositories.yaml ['beta']"),
        (edit(REGISTRY, "  - alpha\n", "  - alpha\n  - beta\n"), public.clone(), "['alpha', 'beta'] does not match the public, non-archived"),
        (edit(REGISTRY, "    inactive_reason: archived repository; retained for history\n", ""), public.clone(), "has no inactive_reason"),
        (REGISTRY.into(), edit(AGENTS, table_row, &format!("{table_row}{}", table_row.replace("alpha", "beta"))), "does not mirror repositories.yaml"),
        (REGISTRY.into(), edit(AGENTS, "## Active public", "## Former public"), "could not locate the active repository table"),
    ];
    let fixture = Fixture::new();
    for (registry, agents, needle) in cases {
        fixture.write("repositories.yaml", &registry);
        fixture.write("AGENTS.md", &agents);
        fixture.expect(&[], 1, needle);
    }
    fs::remove_file(fixture.path("AGENTS.md")).expect("remove AGENTS.md");
    fixture.expect(&[], 1, "AGENTS.md is missing");
    eprintln!("None");
}

/// Report each kind of scorecard defect.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn scorecard_defects_are_reported() {
    eprintln!("parameters=none");
    let cases: [(&[(&str, &str)], &str); 12] = [
        (&[("(5/10", "(9/10")], "criteria scores sum to 5, headline claims 9 earned"),
        (&[("(5/10", "(5/12")], "criteria maxima sum to 10, headline claims 12 applicable"),
        (&[("50/100", "77/100")], "headline total 77 does not equal the normalized 50"),
        (&[("50/100", "5.0.1/100")], "line is missing or malformed"),
        (&[("- Round: 2", "- Rounds: 2")], "line is missing or malformed"),
        (&[("## Penalties", "## Notes")], "missing required section '## Penalties'"),
        (&[("| 2 | 2026", "| 3 | 2026"), ("Round: 2", "Round: 3")], "round history [1, 3] is not the contiguous sequence 1..2"),
        (&[("Round: 2", "Round: 3")], "headline is round 3 but history ends at round 2"),
        (&[("| 2 | 2026-08-28 | 50/100", "| 2 | 2026-08-28 | 49/100")], "latest history score 49 does not match headline total 50"),
        (&[("| 1 | 2026", "| x | 2026"), ("| 2 | 2026", "| y | 2026")], "round history has no parseable rows"),
        (&[("mikaeltorni/alpha>", "mikaeltorni/renamed>")], "does not match registry"),
        (&[("- Canonical URL:", "- URL:")], "missing '- Canonical URL: <...>' line"),
    ];
    let fixture = Fixture::new();
    for (edits, needle) in cases {
        let card = edits.iter().fold(scorecard("alpha"), |text, (from, to)| edit(&text, from, to));
        fixture.write("scorecards/alpha.md", &card);
        fixture.expect(&[], 1, needle);
    }
    let penalized = edit(&edit(&scorecard("alpha"), "50/100", "40/100"), "0 penalty", "1 penalty");
    fixture.write("scorecards/alpha.md", &penalized);
    fixture.expect(&[], 0, "OK: registry");
    fixture.write("scorecards/gamma.md", &scorecard("gamma"));
    fixture.expect(&[], 1, "gamma.md: no repositories.yaml entry claims this scorecard");
    fs::remove_file(fixture.path("scorecards/alpha.md")).expect("remove scorecard");
    fixture.expect(&[], 1, "points at missing scorecard");
    eprintln!("None");
}

/// Check help, flag spellings, wrong usage and unreadable input.
///
/// Parameters: none.
/// Returns: None.
#[test]
fn command_line_statuses_and_messages() {
    eprintln!("parameters=none");
    let fixture = Fixture::new();
    fixture.expect(&["--help"], 0, "usage: check_scorecards.py [-h]");
    fixture.expect(&["--repo=/nonexistent", "-h"], 0, "--stack-reference STACK_REFERENCE");
    for (options, status, message) in [
        (&["--bogus"][..], 2, "unrecognized arguments: --bogus"),
        (&["--stack", "x"], 2, "ambiguous option: --stack"),
        (&["--checkouts-root"], 2, "argument --checkouts-root: expected one argument"),
        (&["--stack-reference", "x"], 2, "--stack-reference requires --stack-manifest"),
        (&["--repo-root=/nonexistent"], 1, "cannot read /nonexistent/repositories.yaml"),
    ] {
        let output = fixture.check(options);
        let errors = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(status), "{errors}");
        assert!(errors.contains(message) && output.stdout.is_empty(), "{errors}");
    }
    eprintln!("None");
}
