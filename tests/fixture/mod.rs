//! A minimal healthy repository in a temporary directory.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

pub const REGISTRY: &str = "\
schema_version: 1
owner: mikaeltorni
inventory_checked_on: 2026-08-28

active_public_repositories:
  - alpha

active_private_repositories:

repositories:
  - id: R_alpha
    name: alpha
    full_name: mikaeltorni/alpha
    visibility: public
    archived: false
    is_fork: false
    default_branch: main
    canonical_url: https://github.com/mikaeltorni/alpha
    scorecard: scorecards/alpha.md
    continuous_seo_review: true
    rename_history: []

  - id: R_beta
    name: beta
    full_name: mikaeltorni/beta
    visibility: public
    archived: true
    is_fork: false
    default_branch: main
    canonical_url: https://github.com/mikaeltorni/beta
    scorecard: scorecards/beta.md
    continuous_seo_review: false
    inactive_reason: archived repository; retained for history
    rename_history: []
";

pub const AGENTS: &str = "\
# Instructions

## Active public repositories at initialization

| Repository | Default branch | Scorecard |
| --- | --- | --- |
| `alpha` | `main` | `scorecards/alpha.md` |

## Active private repositories by explicit request

| Repository | Default branch | Scorecard |
| --- | --- | --- |

## Scorecard ownership and layout

Text.
";

const SCORECARD: &str = "\
# SEO Scorecard — NAME

- Canonical URL: <https://github.com/mikaeltorni/NAME>
- Round: 2   Date: 2026-08-28   Score: 50/100 (5/10 raw, 0 penalty)
- Verdict: in progress

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | x | y |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | measured | — |
| A2 | Topics | 4 | 2 | measured | widen |
| A3 | Homepage URL | 3 | 0 | measured | user-owned |
| A4 | Not counted | 9 | N/A | — | — |

## Not applicable
| ID | Reason |
| --- | --- |
| — | None. |

## Penalties
| ID | Penalty | Points | Evidence |
| --- | --- | ---: | --- |
| — | None | 0 | Audited. |

## Pending user actions
| Action | Why it needs the user | Exact command / draft |
| --- | --- | --- |
| — | — | — |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-08-27 | 20/100 | Baseline. |
| 2 | 2026-08-28 | 50/100 | This round. |
";

/// A temporary repository that is deleted when it goes out of scope.
pub struct Fixture(TempDir);

impl Fixture {
    /// Create a repository that passes every check.
    ///
    /// Parameters: none.
    /// Returns: the fixture.
    pub fn new() -> Self {
        eprintln!("parameters=none");
        let fixture = Fixture(TempDir::new().expect("temporary directory"));
        fs::create_dir(fixture.path("scorecards")).expect("scorecards directory");
        fixture.write("repositories.yaml", REGISTRY);
        fixture.write("AGENTS.md", AGENTS);
        fixture.write("scorecards/alpha.md", &scorecard("alpha"));
        fixture.write("scorecards/beta.md", &scorecard("beta"));
        eprintln!("{:?}", fixture.0.path());
        fixture
    }

    /// Resolve a path inside the fixture.
    ///
    /// Parameters: self - the fixture; name - relative path.
    /// Returns: the absolute path.
    pub fn path(&self, name: &str) -> PathBuf {
        eprintln!("self={:?}, name={name}", self.0.path());
        let path = self.0.path().join(name);
        eprintln!("{path:?}");
        path
    }

    /// Replace one file.
    ///
    /// Parameters: self - the fixture; name - relative path; text - new contents.
    /// Returns: None.
    pub fn write(&self, name: &str, text: &str) {
        eprintln!("self={:?}, name={name}, text={} bytes", self.0.path(), text.len());
        fs::write(self.path(name), text).expect("fixture file");
        eprintln!("None");
    }

    /// Run the checker on this repository.
    ///
    /// Parameters: self - the fixture; options - extra arguments.
    /// Returns: the finished process.
    pub fn check(&self, options: &[&str]) -> Output {
        eprintln!("self={:?}, options={options:?}", self.0.path());
        let output = Command::new(env!("CARGO_BIN_EXE_check-scorecards"))
            .arg("--repo-root")
            .arg(self.0.path())
            .args(options)
            .env("SEO_PROJECT_ROOT", self.0.path())
            .env_remove("SEO_LOG_LEVEL")
            .env_remove("SEO_LOG_FILE")
            .output()
            .expect("checker starts");
        eprintln!("{}", output.status);
        output
    }

    /// Run the checker and assert its exit status and one report text.
    ///
    /// Parameters: self - the fixture; options - extra arguments; status - expected exit status; needle - text required on stdout.
    /// Returns: None.
    pub fn expect(&self, options: &[&str], status: i32, needle: &str) {
        eprintln!("self={:?}, options={options:?}, status={status}, needle={needle}", self.0.path());
        let output = self.check(options);
        let report = String::from_utf8_lossy(&output.stdout);
        assert_eq!(output.status.code(), Some(status), "expected {needle:?}: {report}");
        assert!(report.contains(needle), "expected {needle:?}: {report}");
        eprintln!("None");
    }
}

/// Build a structurally valid scorecard: 5 of 10 points in round 2.
///
/// Parameters: name - repository name.
/// Returns: the scorecard text.
pub fn scorecard(name: &str) -> String {
    eprintln!("name={name}");
    let text = SCORECARD.replace("NAME", name);
    eprintln!("{} bytes", text.len());
    text
}

/// Replace text that must be present, so a changed fixture cannot hide a test case.
///
/// Parameters: text - source; from - text to find; to - replacement.
/// Returns: the edited text.
pub fn edit(text: &str, from: &str, to: &str) -> String {
    eprintln!("text={} bytes, from={from:?}, to={to:?}", text.len());
    assert!(text.contains(from), "{from:?} is not in the fixture");
    let edited = text.replace(from, to);
    eprintln!("{} bytes", edited.len());
    edited
}

/// Run one Git command and require success.
///
/// Parameters: folder - working folder; arguments - Git arguments.
/// Returns: None.
pub fn git(folder: &Path, arguments: &[&str]) {
    eprintln!("folder={folder:?}, arguments={arguments:?}");
    assert!(Command::new("git").arg("-C").arg(folder).args(arguments).status().expect("git starts").success());
    eprintln!("None");
}
