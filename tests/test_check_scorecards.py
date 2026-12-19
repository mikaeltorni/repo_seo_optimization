"""Tests for scripts/check_scorecards.py.

Each test builds a minimal repository in a temporary directory, so the suite
never depends on — or mutates — the real registry, and proves that every check
group both passes a healthy repository and reports a specific defect.
"""

from __future__ import annotations

import json
import subprocess
import sys
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "scripts"))

import check_scorecards  # noqa: E402

REGISTRY = """\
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
"""

AGENTS = """\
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
"""


def scorecard(name: str, *, round_no: int = 2, total: str = "50", earned: str = "5",
              maximum: str = "10", penalty: str = "0", history: str | None = None) -> str:
    """Build a minimal but structurally valid scorecard for ``name``."""
    default_history = (
        "| 1 | 2026-08-27 | 20/100 | Baseline. |\n"
        f"| {round_no} | 2026-08-28 | {total}/100 | This round. |\n"
    )
    return f"""\
# SEO Scorecard — {name}

- Canonical URL: <https://github.com/mikaeltorni/{name}>
- Round: {round_no}   Date: 2026-08-28   Score: {total}/100 ({earned}/{maximum} raw, {penalty} penalty)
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
{history if history is not None else default_history}"""


def registry_with_active_private_repository() -> str:
    """Return the base fixture with beta explicitly active while private."""
    return REGISTRY.replace(
        "active_public_repositories:\n  - alpha\n",
        "active_public_repositories:\n  - alpha\n\nactive_private_repositories:\n  - beta\n",
    ).replace(
        "    visibility: public\n    archived: true\n",
        "    visibility: private\n    archived: false\n",
    ).replace(
        "    continuous_seo_review: false\n"
        "    inactive_reason: archived repository; retained for history\n",
        "    continuous_seo_review: true\n",
    )


def agents_with_active_private_repository(name: str) -> str:
    """Return the base AGENTS fixture with one explicit private entry."""
    return AGENTS.replace(
        "## Scorecard ownership and layout",
        f"| `{name}` | `main` | `scorecards/{name}.md` |\n\n"
        "## Scorecard ownership and layout",
    )


def make_public_checkout(checkouts: Path, name: str = "alpha") -> Path:
    """Create a physical Git checkout whose origin matches the registry.

    Parameters: checkouts - parent directory that holds the physical checkouts; name - checkout directory and repository name.
    Returns: the path of the new checkout.
    """
    print(f"checkouts={checkouts} name={name}")
    checkout = checkouts / name
    checkout.mkdir(parents=True)
    subprocess.run(["git", "init", "-q", str(checkout)], check=True)
    subprocess.run(
        ["git", "-C", str(checkout), "remote", "add", "origin",
         f"https://github.com/mikaeltorni/{name}.git"],
        check=True,
    )
    print(f"checkout={checkout}")
    return checkout


def checkout_checker_command(root: Path, checkouts: Path) -> list:
    """Build the checker CLI invocation for one repository and checkouts root.

    Parameters: root - repository root passed with --repo-root; checkouts - directory passed with --checkouts-root.
    Returns: the argument list for scripts/check_scorecards.py.
    """
    print(f"root={root} checkouts={checkouts}")
    command = [
        sys.executable, str(Path(check_scorecards.__file__).resolve()),
        "--repo-root", str(root), "--checkouts-root", str(checkouts),
    ]
    print(f"command={command}")
    return command


def run_checker(command: list) -> subprocess.CompletedProcess:
    """Run the checker CLI once and capture the result without raising.

    Parameters: command - argument list built by checkout_checker_command.
    Returns: the completed process with captured stdout and stderr.
    """
    print(f"command={command}")
    result = subprocess.run(command, capture_output=True, text=True, check=False)
    print(f"result.returncode={result.returncode}")
    return result


def git_in(checkout: Path, *args: str) -> None:
    """Run one git command inside a checkout.

    Parameters: checkout - path of the Git checkout; args - git arguments that follow -C.
    Returns: None.
    """
    print(f"checkout={checkout} args={args}")
    subprocess.run(["git", "-C", str(checkout), *args], check=True)
    print(None)


def assert_checker_outcome(case: unittest.TestCase, command: list,
                           returncode: int, needle: str | None = None) -> None:
    """Run the checker and assert its exit code plus an optional stdout diagnostic.

    Parameters: case - test case used for the assertions; command - checker CLI argument list; returncode - expected process exit code; needle - optional substring required in stdout.
    Returns: None.
    """
    print(f"case={case} command={command} returncode={returncode} needle={needle}")
    result = run_checker(command)
    case.assertEqual(result.returncode, returncode, msg=result.stdout + result.stderr)
    if needle is not None:
        case.assertIn(needle, result.stdout)
    print(None)


def verify_equivalent_origin_urls(case: unittest.TestCase, checkout: Path, command: list) -> None:
    """Accept every equivalent spelling of the canonical origin fetch URL.

    Parameters: case - test case used for subTest and assertions; checkout - physical alpha checkout; command - checker CLI argument list.
    Returns: None.
    """
    print(f"case={case} checkout={checkout} command={command}")
    for origin in (
        "https://github.com/mikaeltorni/alpha.git",
        "git@github.com:mikaeltorni/alpha.git",
        "ssh://git@github.com/mikaeltorni/alpha.git",
    ):
        with case.subTest(origin=origin):
            git_in(checkout, "remote", "set-url", "origin", origin)
            assert_checker_outcome(case, command, 0)
    print(None)


def verify_push_url_matching(case: unittest.TestCase, checkout: Path, command: list) -> None:
    """Accept a matching push URL and reject one aimed at another repository.

    Parameters: case - test case used for assertions; checkout - physical alpha checkout; command - checker CLI argument list.
    Returns: None.
    """
    print(f"case={case} checkout={checkout} command={command}")
    git_in(checkout, "config", "--add", "remote.origin.pushurl",
           "git@github.com:mikaeltorni/alpha.git")
    assert_checker_outcome(case, command, 0)
    git_in(checkout, "config", "--add", "remote.origin.pushurl",
           "https://github.com/mikaeltorni/old-alpha")
    assert_checker_outcome(case, command, 1, "alpha origin push URL does not match")
    print(None)


def verify_push_url_without_git_suffix(case: unittest.TestCase, checkout: Path, command: list) -> None:
    """Accept a push URL without the .git suffix while the fetch URL stays equivalent.

    Parameters: case - test case used for assertions; checkout - physical alpha checkout; command - checker CLI argument list.
    Returns: None.
    """
    print(f"case={case} checkout={checkout} command={command}")
    git_in(checkout, "config", "--unset-all", "remote.origin.pushurl")
    git_in(checkout, "config", "--add", "remote.origin.pushurl",
           "https://github.com/mikaeltorni/alpha")
    git_in(checkout, "config", "--add", "remote.origin.url",
           "git@github.com:mikaeltorni/alpha.git")
    assert_checker_outcome(case, command, 0)
    print(None)


def verify_stale_origin_url_rejected(case: unittest.TestCase, checkout: Path, command: list) -> None:
    """Reject a fetch URL list that also contains a stale repository URL.

    Parameters: case - test case used for assertions; checkout - physical alpha checkout; command - checker CLI argument list.
    Returns: None.
    """
    print(f"case={case} checkout={checkout} command={command}")
    git_in(checkout, "config", "--add", "remote.origin.url",
           "https://github.com/mikaeltorni/old-alpha")
    assert_checker_outcome(case, command, 1, "alpha origin does not match")
    print(None)


def verify_reset_origin_then_stale_set_url(case: unittest.TestCase, checkout: Path, command: list) -> None:
    """Reject the checkout after resetting its config and setting a stale origin URL.

    Parameters: case - test case used for assertions; checkout - physical alpha checkout; command - checker CLI argument list.
    Returns: None.
    """
    print(f"case={case} checkout={checkout} command={command}")
    git_in(checkout, "config", "--unset-all", "remote.origin.url")
    git_in(checkout, "config", "--add", "remote.origin.url",
           "https://github.com/mikaeltorni/alpha")
    git_in(checkout, "config", "--unset-all", "remote.origin.pushurl")
    git_in(checkout, "remote", "set-url", "origin",
           "https://github.com/mikaeltorni/old-alpha")
    assert_checker_outcome(case, command, 1, "alpha origin does not match")
    print(None)


def verify_symlinked_and_missing_checkouts_rejected(
    case: unittest.TestCase, checkouts: Path, checkout: Path, command: list
) -> None:
    """Reject a symlinked checkout path and, once removed, a missing checkout.

    Parameters: case - test case used for assertions; checkouts - parent directory of the checkout; checkout - physical alpha checkout path; command - checker CLI argument list.
    Returns: None.
    """
    print(f"case={case} checkouts={checkouts} checkout={checkout} command={command}")
    former = checkouts / "old-alpha"
    checkout.rename(former)
    checkout.symlink_to(former, target_is_directory=True)
    assert_checker_outcome(case, command, 1, "alpha is a symlink")
    checkout.unlink()
    assert_checker_outcome(case, command, 1, "alpha checkout is missing")
    print(None)


def verify_non_git_checkout_rejected(
    case: unittest.TestCase, checkouts: Path, checkout: Path, command: list
) -> None:
    """Reject a checkout directory that is not a Git checkout root.

    Parameters: case - test case used for assertions; checkouts - parent directory of the checkout; checkout - physical alpha checkout path; command - checker CLI argument list.
    Returns: None.
    """
    print(f"case={case} checkouts={checkouts} checkout={checkout} command={command}")
    subprocess.run(["git", "init", "-q", str(checkouts)], check=True)
    checkout.mkdir()
    assert_checker_outcome(case, command, 1, "alpha is not a Git checkout root")
    print(None)


class CheckScorecardsTest(unittest.TestCase):
    """Exercise run_checks against healthy and deliberately broken repositories."""

    def setUp(self) -> None:
        self._tmp = TemporaryDirectory()
        self.root = Path(self._tmp.name)
        (self.root / "scorecards").mkdir()
        self.write_registry(REGISTRY)
        (self.root / "AGENTS.md").write_text(AGENTS, encoding="utf-8")
        self.write_scorecard("alpha")
        self.write_scorecard("beta")
        self.addCleanup(self._tmp.cleanup)

    def write_registry(self, text: str) -> None:
        (self.root / "repositories.yaml").write_text(text, encoding="utf-8")

    def write_scorecard(self, name: str, **kwargs: object) -> None:
        (self.root / "scorecards" / f"{name}.md").write_text(
            scorecard(name, **kwargs), encoding="utf-8"  # type: ignore[arg-type]
        )

    def assert_problem(self, needle: str) -> None:
        problems = check_scorecards.run_checks(self.root)
        self.assertTrue(
            any(needle in problem for problem in problems),
            msg=f"expected a problem containing {needle!r}, got {problems}",
        )

    def test_healthy_repository_reports_no_problems(self) -> None:
        self.assertEqual(check_scorecards.run_checks(self.root), [])

    def test_cli_rejects_conflicting_repository_identities(self) -> None:
        """Reject conflicting GitHub IDs and inconsistent canonical names.

        Parameters: self - test case with an isolated registry and scorecards.
        Returns: None.
        """
        print(f"self={self}")
        checker = Path(check_scorecards.__file__).resolve()
        cases = (
            (REGISTRY.replace("id: R_beta", "id: R_alpha"), "alpha", "duplicate GitHub ID R_alpha"),
            (REGISTRY + REGISTRY[REGISTRY.index("  - id: R_beta"):], "alpha", "duplicate GitHub ID R_beta"),
            (REGISTRY.replace("full_name: mikaeltorni/alpha", "full_name: mikaeltorni/old-alpha"),
             "alpha", "full_name mikaeltorni/old-alpha does not match"),
            (REGISTRY.replace("canonical_url: https://github.com/mikaeltorni/alpha",
                              "canonical_url: https://github.com/mikaeltorni/old-alpha"),
             "old-alpha", "canonical URL https://github.com/mikaeltorni/old-alpha does not match"),
        )
        for registry, scorecard_slug, diagnostic in cases:
            with self.subTest(diagnostic=diagnostic):
                self.write_registry(registry)
                card = scorecard("alpha").replace("mikaeltorni/alpha>", f"mikaeltorni/{scorecard_slug}>")
                (self.root / "scorecards" / "alpha.md").write_text(card, encoding="utf-8")
                result = subprocess.run(
                    [sys.executable, str(checker), "--repo-root", str(self.root)],
                    capture_output=True, text=True, check=False,
                )
                self.assertEqual(result.returncode, 1, msg=result.stdout + result.stderr)
                self.assertIn(diagnostic, result.stdout)
        print(None)

    def test_cli_verifies_physical_public_checkouts(self) -> None:
        """Verify public checkout paths and effective GitHub fetch and push destinations.

        Parameters: self - test case with an isolated registry and scorecards.
        Returns: None.
        """
        print(f"self={self}")
        checkouts = self.root / "projects"
        alpha = make_public_checkout(checkouts)
        command = checkout_checker_command(self.root, checkouts)
        verify_equivalent_origin_urls(self, alpha, command)
        verify_push_url_matching(self, alpha, command)
        verify_push_url_without_git_suffix(self, alpha, command)
        verify_stale_origin_url_rejected(self, alpha, command)
        verify_reset_origin_then_stale_set_url(self, alpha, command)
        verify_symlinked_and_missing_checkouts_rejected(self, checkouts, alpha, command)
        verify_non_git_checkout_rejected(self, checkouts, alpha, command)
        print(None)

    def test_cli_matches_stack_manifest_by_immutable_id(self) -> None:
        """Verify public MT Stack identity fields against the registry.

        Parameters: self - test case with isolated registry and scorecards.
        Returns: None.
        """
        print(f"self={self}")
        manifest = self.root / "repositories.json"
        current = {
            "github_id": "R_alpha", "name": "alpha", "branch": "main",
            "source": "https://github.com/mikaeltorni/alpha.git", "visibility": "public",
            "kind": "linked",
        }
        cases = (
            (json.dumps([current]), 0, "OK: MT Stack manifest"),
            (json.dumps([dict(current, name="old-alpha")]), 1, "name does not match"),
            (json.dumps([dict(current, source="https://github.com/mikaeltorni/old-alpha")]),
             1, "source does not match"),
            (json.dumps([dict(current, branch="master")]), 1, "branch does not match"),
            (json.dumps([dict(current, visibility="private")]), 1, "visibility does not match"),
            (json.dumps([dict(current, github_id="R_unknown")]), 1, "unknown GitHub ID R_unknown"),
            (json.dumps([dict(current, github_id="R_beta")]), 1, "GitHub ID R_beta is not active and public"),
            (json.dumps([current, current]), 1, "duplicate GitHub ID R_alpha"),
            (json.dumps([dict(current, github_id=None)]), 1, "invalid github_id"),
            (json.dumps({}), 1, "expected a JSON list"),
            ("[", 1, "cannot read manifest"),
        )
        command = [
            sys.executable, str(Path(check_scorecards.__file__).resolve()),
            "--repo-root", str(self.root), "--stack-manifest", str(manifest),
        ]
        for data, status, message in cases:
            with self.subTest(data=data):
                manifest.write_text(data, encoding="utf-8")
                result = subprocess.run(command, capture_output=True, text=True, check=False)
                self.assertEqual(result.returncode, status, msg=result.stdout + result.stderr)
                self.assertIn(message, result.stdout)
        print(None)

    def test_cli_checks_stack_membership_against_reference(self) -> None:
        """Check exact MT Stack membership without requiring a fixed inventory size.

        Parameters: self - test case with isolated registry and scorecards.
        Returns: None.
        """
        print(f"self={self}")
        manifest = self.root / "repositories.json"
        reference = self.root / "published-stack.json"
        component = {
            "github_id": "R_alpha", "name": "alpha", "branch": "main",
            "source": "https://github.com/mikaeltorni/alpha", "visibility": "public",
        }
        published_component = dict(component, name="former-alpha")
        command = [
            sys.executable, str(Path(check_scorecards.__file__).resolve()),
            "--repo-root", str(self.root),
        ]
        options = ["--stack-manifest", str(manifest), "--stack-reference", str(reference)]
        cases = (
            ([component], [published_component], 0, "matches the reference"),
            ([], [component], 1, "missing GitHub ID R_alpha"),
            ([component], [], 1, "unexpected GitHub ID R_alpha"),
            ([component], [component, component], 1, "duplicate GitHub ID R_alpha"),
            ([component], [{}], 1, "invalid github_id"),
            ([component], {}, 1, "expected a JSON list"),
        )
        for current, expected, status, message in cases:
            with self.subTest(current=current, reference=expected):
                manifest.write_text(json.dumps(current), encoding="utf-8")
                reference.write_text(json.dumps(expected), encoding="utf-8")
                result = subprocess.run(command + options, capture_output=True, text=True, check=False)
                self.assertEqual(result.returncode, status, msg=result.stdout + result.stderr)
                self.assertIn(message, result.stdout)
        result = subprocess.run(command + options[2:], capture_output=True, text=True, check=False)
        self.assertEqual(result.returncode, 2, msg=result.stdout + result.stderr)
        self.assertIn("--stack-reference requires --stack-manifest", result.stderr)
        print(None)

    def test_cli_reconciles_public_github_inventory_by_id(self) -> None:
        """Check GitHub snapshot drift through the public checker.

        Parameters: self - test case with isolated registry and scorecards.
        Returns: None.
        """
        print(f"self={self}")
        snapshot = self.root / "github.json"
        alpha = {
            "id": "R_alpha", "name": "alpha", "nameWithOwner": "mikaeltorni/alpha",
            "url": "https://github.com/mikaeltorni/alpha", "defaultBranchRef": {"name": "main"},
            "isPrivate": False, "isArchived": False, "isFork": False,
        }
        renamed = dict(
            alpha, name="new-alpha", nameWithOwner="mikaeltorni/new-alpha",
            url="https://github.com/mikaeltorni/new-alpha",
        )
        cases = (
            ([alpha], 0, "OK: GitHub public inventory"),
            ([renamed], 1, "R_alpha name differs"),
            ([dict(alpha, nameWithOwner="other/alpha")], 1, "R_alpha full_name differs"),
            ([dict(alpha, url="https://github.com/mikaeltorni/old-alpha")], 1, "R_alpha canonical_url differs"),
            ([dict(alpha, defaultBranchRef={"name": "master"})], 1, "R_alpha default_branch differs"),
            ([dict(alpha, isFork=True)], 1, "R_alpha is_fork differs"),
            ([dict(alpha, isArchived=True)], 1, "R_alpha archived differs"),
            ([dict(alpha, isPrivate=True)], 1, "snapshot contains a private repository"),
            ([dict(alpha, id="R_new")], 1, "unregistered public GitHub ID R_new"),
            ([alpha, alpha], 1, "duplicate GitHub ID R_alpha"),
            ([dict(alpha, defaultBranchRef=None)], 1, "R_alpha has invalid defaultBranchRef"),
            ([], 1, "active public GitHub ID R_alpha is missing"),
            ({}, 1, "expected a JSON list"),
        )
        command = [
            sys.executable, str(Path(check_scorecards.__file__).resolve()),
            "--repo-root", str(self.root), "--github-inventory", str(snapshot),
        ]
        for data, status, message in cases:
            with self.subTest(data=data):
                snapshot.write_text(json.dumps(data), encoding="utf-8")
                result = subprocess.run(command, capture_output=True, text=True, check=False)
                self.assertEqual(result.returncode, status, msg=result.stdout + result.stderr)
                self.assertIn(message, result.stdout)
        print(None)

    def test_parse_registry_reads_entries_and_active_list(self) -> None:
        registry = check_scorecards.parse_registry(self.root / "repositories.yaml")
        self.assertEqual(registry["active"], ["alpha"])
        self.assertEqual(registry["active_public"], ["alpha"])
        self.assertEqual(registry["active_private"], [])
        self.assertEqual([e["name"] for e in registry["repositories"]], ["alpha", "beta"])
        self.assertEqual(registry["repositories"][1]["archived"], "true")

    def test_private_repository_can_be_opted_into_continuous_review(self) -> None:
        self.write_registry(registry_with_active_private_repository())
        (self.root / "AGENTS.md").write_text(
            agents_with_active_private_repository("beta"), encoding="utf-8"
        )

        self.assertEqual(check_scorecards.run_checks(self.root), [])

    def test_active_private_registry_list_must_match_repository_state(self) -> None:
        registry = registry_with_active_private_repository().replace(
            "active_private_repositories:\n  - beta\n",
            "active_private_repositories:\n",
        )
        self.write_registry(registry)
        (self.root / "AGENTS.md").write_text(
            agents_with_active_private_repository("beta"), encoding="utf-8"
        )

        self.assert_problem("active_private_repositories")

    def test_private_registry_list_must_be_declared(self) -> None:
        self.write_registry(REGISTRY.replace("active_private_repositories:\n\n", ""))

        self.assert_problem("active_private_repositories list is missing")

    def test_active_private_table_must_match_registry(self) -> None:
        self.write_registry(registry_with_active_private_repository())
        (self.root / "AGENTS.md").write_text(
            agents_with_active_private_repository("gamma"), encoding="utf-8"
        )

        self.assert_problem("active private table")

    def test_missing_scorecard_file_is_reported(self) -> None:
        (self.root / "scorecards" / "alpha.md").unlink()
        self.assert_problem("points at missing scorecard")

    def test_active_list_must_match_registry_state(self) -> None:
        self.write_registry(REGISTRY.replace("  - alpha\n", "  - alpha\n  - beta\n"))
        self.assert_problem("does not match the public, non-archived")

    def test_inactive_entry_without_reason_is_reported(self) -> None:
        self.write_registry(REGISTRY.replace("    inactive_reason: archived repository; retained for history\n", ""))
        self.assert_problem("has no inactive_reason")

    def test_agents_table_drift_is_reported(self) -> None:
        (self.root / "AGENTS.md").write_text(
            AGENTS.replace("| `alpha` | `main` | `scorecards/alpha.md` |",
                           "| `alpha` | `main` | `scorecards/alpha.md` |\n| `beta` | `main` | `scorecards/beta.md` |"),
            encoding="utf-8",
        )
        self.assert_problem("does not mirror repositories.yaml")

    def test_criteria_sum_must_match_headline_earned(self) -> None:
        self.write_scorecard("alpha", earned="9")
        self.assert_problem("criteria scores sum to 5, headline claims 9 earned")

    def test_criteria_maxima_must_match_applicable_max(self) -> None:
        self.write_scorecard("alpha", maximum="12", total="42")
        self.assert_problem("criteria maxima sum to 10, headline claims 12 applicable")

    def test_normalized_total_must_match(self) -> None:
        self.write_scorecard("alpha", total="77", history="| 1 | 2026-08-27 | 20/100 | Baseline. |\n| 2 | 2026-08-28 | 77/100 | This round. |\n")
        self.assert_problem("does not equal the normalized 50")

    def test_penalty_is_subtracted_from_the_normalized_total(self) -> None:
        self.write_scorecard(
            "alpha", earned="5", penalty="1", total="40",
            history="| 1 | 2026-08-27 | 20/100 | Baseline. |\n| 2 | 2026-08-28 | 40/100 | This round. |\n",
        )
        self.assertEqual(check_scorecards.run_checks(self.root), [])

    def test_missing_required_section_is_reported(self) -> None:
        path = self.root / "scorecards" / "alpha.md"
        path.write_text(path.read_text(encoding="utf-8").replace("## Penalties", "## Notes"), encoding="utf-8")
        self.assert_problem("missing required section '## Penalties'")

    def test_non_contiguous_round_history_is_reported(self) -> None:
        self.write_scorecard(
            "alpha", round_no=3,
            history="| 1 | 2026-08-27 | 20/100 | Baseline. |\n| 3 | 2026-08-28 | 50/100 | This round. |\n",
        )
        self.assert_problem("is not the contiguous sequence")

    def test_history_must_end_at_the_headline_round(self) -> None:
        self.write_scorecard(
            "alpha", round_no=3,
            history="| 1 | 2026-08-27 | 20/100 | Baseline. |\n| 2 | 2026-08-28 | 50/100 | Older round. |\n",
        )
        self.assert_problem("history ends at round 2")

    def test_canonical_url_drift_is_reported(self) -> None:
        path = self.root / "scorecards" / "alpha.md"
        path.write_text(
            path.read_text(encoding="utf-8").replace("mikaeltorni/alpha>", "mikaeltorni/renamed>"),
            encoding="utf-8",
        )
        self.assert_problem("does not match registry")

    def test_orphan_scorecard_is_reported(self) -> None:
        self.write_scorecard("gamma")
        self.assert_problem("no repositories.yaml entry claims this scorecard")


if __name__ == "__main__":
    unittest.main()
