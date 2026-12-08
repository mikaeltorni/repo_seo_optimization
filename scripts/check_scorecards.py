#!/usr/bin/env python3
"""Verify the SEO registry and every scorecard before a round is committed.

`AGENTS.md` requires that each scorecard's file path matches
``repositories.yaml``, that its rubric rows sum to its headline score, and that
its round history is complete. This script performs those checks mechanically so
a round cannot be committed on an unverified number.

Components
----------
parse_registry(path)
    Minimal reader for this repository's own flat ``repositories.yaml`` layout.
check_registry / check_agents_table / check_scorecard
    The three independent check groups, each returning a list of problems.
main(argv)
    CLI entry point. Prints a report on stdout and exits non-zero on failure.

Usage
-----
    python3 scripts/check_scorecards.py            # check the whole repository
    python3 scripts/check_scorecards.py --repo-root /path/to/seo_optimization

Diagnostics go to stderr through :mod:`seo_logging`; stdout carries only the
documented report, so the exit status and report can be consumed by a wrapper.
"""

from __future__ import annotations

import argparse
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))

from seo_logging import get_logger, traced  # noqa: E402

log = get_logger(__name__)

#: Sections every scorecard must retain, per AGENTS.md.
REQUIRED_SECTIONS = (
    "## Keyword model",
    "## Criteria",
    "## Not applicable",
    "## Penalties",
    "## Pending user actions",
    "## Round history",
)

_HEADLINE = re.compile(
    r"^- Round:\s*(?P<round>\d+)\s+Date:\s*(?P<date>\d{4}-\d{2}-\d{2})\s+"
    r"Score:\s*(?P<total>[\d.]+)/100\s*\(\s*(?P<earned>[\d.]+)/(?P<max>[\d.]+) raw,\s*"
    r"(?P<penalty>[\d.]+) penalt",
    re.MULTILINE,
)
_CANONICAL = re.compile(r"^- Canonical URL:\s*<(?P<url>[^>]+)>", re.MULTILINE)


@traced
def parse_registry(path: Path) -> dict[str, Any]:
    """Parse this repository's ``repositories.yaml``.

    The file is a hand-maintained, flat mapping of scalar keys plus two lists,
    so it is read with a narrow parser rather than adding a YAML dependency.

    Parameters
    ----------
    path:
        Absolute path to ``repositories.yaml``.

    Returns
    -------
    dict with ``active_public``, ``active_private``, an
    ``active_private_declared`` flag, and the legacy ``active`` alias for
    public repository names, plus ``repositories`` (per-repository key/value
    dicts with values kept as strings).
    """
    active_public: list[str] = []
    active_private: list[str] = []
    active_private_declared = False
    repositories: list[dict[str, str]] = []
    section = None
    current: dict[str, str] | None = None

    for raw in path.read_text(encoding="utf-8").splitlines():
        if not raw.strip() or raw.lstrip().startswith("#"):
            continue
        if raw.startswith("active_public_repositories:"):
            section = "active_public"
            continue
        if raw.startswith("active_private_repositories:"):
            section = "active_private"
            active_private_declared = True
            continue
        if raw.startswith("repositories:"):
            section = "repositories"
            continue
        if not raw.startswith(" ") and raw.rstrip().endswith(":"):
            section = None
            continue

        if section == "active_public" and raw.startswith("  - "):
            active_public.append(raw[4:].strip())
        elif section == "active_private" and raw.startswith("  - "):
            active_private.append(raw[4:].strip())
        elif section == "repositories":
            if raw.startswith("  - "):
                current = {}
                repositories.append(current)
                raw = "    " + raw[4:]
            if current is not None and ":" in raw:
                key, _, value = raw.strip().partition(":")
                current[key.strip()] = value.strip()

    log.info(
        "registry: %d entries, %d active public, %d active private",
        len(repositories), len(active_public), len(active_private),
    )
    return {
        "active": active_public,  # Compatibility alias for existing callers.
        "active_public": active_public,
        "active_private": active_private,
        "active_private_declared": active_private_declared,
        "repositories": repositories,
    }


@traced
def check_registry(root: Path, registry: dict[str, Any]) -> list[str]:
    """Check repository identities, active lists, and scorecard paths.

    Parameters: root - repository root containing scorecards; registry - parsed registry.
    Returns: the registry problems, or an empty list when the registry is consistent.
    """
    print(f"root={root}, registry={registry}", file=sys.stderr)
    problems: list[str] = []
    expected_active_public = []
    expected_active_private = []
    names_by_id: dict[str, str] = {}
    if not registry.get("active_private_declared", False):
        problems.append("registry: active_private_repositories list is missing")

    for entry in registry["repositories"]:
        name = entry.get("name", "<unnamed>")
        for key in (
            "id", "name", "full_name", "visibility", "archived",
            "scorecard", "canonical_url", "continuous_seo_review",
        ):
            if key not in entry:
                problems.append(f"registry: {name} is missing required key '{key}'")

        github_id = entry.get("id")
        if github_id:
            first_name = names_by_id.get(github_id)
            if first_name is None:
                names_by_id[github_id] = name
            else:
                problems.append(f"registry: duplicate GitHub ID {github_id} for {first_name} and {name}")

        full_name = entry.get("full_name")
        if full_name and not re.fullmatch(rf"[^/\s]+/{re.escape(name)}", full_name):
            problems.append(f"registry: {name} full_name {full_name} does not match the repository name")
        canonical_url = entry.get("canonical_url")
        if full_name and canonical_url and canonical_url != f"https://github.com/{full_name}":
            problems.append(f"registry: {name} canonical URL {canonical_url} does not match {full_name}")

        scorecard = entry.get("scorecard")
        if scorecard and not (root / scorecard).is_file():
            problems.append(f"registry: {name} points at missing scorecard {scorecard}")
        if scorecard and scorecard != f"scorecards/{name}.md":
            problems.append(f"registry: {name} scorecard path {scorecard} does not match its current name")

        is_reviewed = entry.get("continuous_seo_review") == "true"
        if is_reviewed and entry.get("archived") != "false":
            problems.append(f"registry: archived repository {name} cannot receive continuous SEO review")
        elif is_reviewed and entry.get("visibility") == "public":
            expected_active_public.append(name)
        elif is_reviewed and entry.get("visibility") == "private":
            expected_active_private.append(name)
        elif is_reviewed:
            problems.append(f"registry: active repository {name} has unsupported visibility")
        elif "inactive_reason" not in entry:
            problems.append(f"registry: inactive repository {name} has no inactive_reason")

    if expected_active_public != registry["active_public"]:
        problems.append(
            "registry: active_public_repositories "
            f"{registry['active_public']} does not match the public, non-archived, "
            f"continuously reviewed entries {expected_active_public}"
        )
    if expected_active_private != registry["active_private"]:
        problems.append(
            "registry: active_private_repositories "
            f"{registry['active_private']} does not match the private, non-archived, "
            f"continuously reviewed entries {expected_active_private}"
        )
    print(problems, file=sys.stderr)
    return problems


@traced
def check_agents_table(root: Path, registry: dict[str, Any]) -> list[str]:
    """Check that the AGENTS.md public table mirrors the public registry list.

    Parameters
    ----------
    root:
        Repository root containing ``AGENTS.md``.
    registry:
        The mapping returned by :func:`parse_registry`.
    """
    agents = root / "AGENTS.md"
    if not agents.is_file():
        return ["AGENTS.md is missing"]

    text = agents.read_text(encoding="utf-8")
    start = text.find("## Active public repositories at initialization")
    end = text.find("##", start + 10)
    if start < 0 or end < 0:
        return ["AGENTS.md: could not locate the active repository table"]

    listed = re.findall(r"^\|\s*`([^`]+)`\s*\|", text[start:end], re.MULTILINE)
    if listed != registry["active_public"]:
        return [
            "AGENTS.md: active public table "
            f"{listed} does not mirror repositories.yaml {registry['active_public']}"
        ]
    return []


@traced
def check_agents_private_table(root: Path, registry: dict[str, Any]) -> list[str]:
    """Check that the AGENTS.md private table mirrors the explicit opt-in list.

    Parameters
    ----------
    root:
        Repository root containing ``AGENTS.md``.
    registry:
        The mapping returned by :func:`parse_registry`.
    """
    agents = root / "AGENTS.md"
    if not agents.is_file():
        return ["AGENTS.md is missing"]

    text = agents.read_text(encoding="utf-8")
    start = text.find("## Active private repositories by explicit request")
    end = text.find("##", start + 10)
    if start < 0 or end < 0:
        return ["AGENTS.md: could not locate the active private repository table"]

    listed = re.findall(r"^\|\s*`([^`]+)`\s*\|", text[start:end], re.MULTILINE)
    if listed != registry["active_private"]:
        return [
            "AGENTS.md: active private table "
            f"{listed} does not mirror repositories.yaml {registry['active_private']}"
        ]
    return []


@traced
def check_scorecard(path: Path, canonical_url: str | None) -> list[str]:
    """Check one scorecard's sections, arithmetic, and round history.

    Parameters
    ----------
    path:
        Absolute path to the scorecard Markdown file.
    canonical_url:
        The canonical URL the registry records for this repository, or ``None``
        to skip the cross-check.
    """
    name = path.name
    problems: list[str] = []
    text = path.read_text(encoding="utf-8")

    for section in REQUIRED_SECTIONS:
        if section not in text:
            problems.append(f"{name}: missing required section '{section}'")

    canonical = _CANONICAL.search(text)
    if not canonical:
        problems.append(f"{name}: missing '- Canonical URL: <...>' line")
    elif canonical_url and canonical.group("url") != canonical_url:
        problems.append(
            f"{name}: canonical URL {canonical.group('url')} does not match registry {canonical_url}"
        )

    headline = _HEADLINE.search(text)
    if not headline:
        problems.append(f"{name}: headline '- Round: N Date: ... Score: ...' line is missing or malformed")
        return problems

    earned_rows, max_rows = _sum_criteria(text)
    earned = float(headline.group("earned"))
    applicable_max = float(headline.group("max"))
    penalty = float(headline.group("penalty"))
    total = float(headline.group("total"))

    if abs(earned_rows - earned) > 1e-9:
        problems.append(f"{name}: criteria scores sum to {earned_rows:g}, headline claims {earned:g} earned")
    if abs(max_rows - applicable_max) > 1e-9:
        problems.append(f"{name}: criteria maxima sum to {max_rows:g}, headline claims {applicable_max:g} applicable")

    expected_total = max(0.0, round(100 * (earned - penalty) / applicable_max, 1)) if applicable_max else 0.0
    if abs(expected_total - total) > 0.05:
        problems.append(f"{name}: headline total {total:g} does not equal the normalized {expected_total:g}")

    problems.extend(_check_history(name, text, int(headline.group("round")), total))
    return problems


def _sum_criteria(text: str) -> tuple[float, float]:
    """Sum the Max and Score columns of the Criteria table.

    Returns ``(earned, applicable_max)``. Rows whose score is ``N/A`` are
    excluded from both sums, matching the rubric's normalization rule.
    """
    start = text.find("## Criteria")
    end = text.find("## Not applicable", start)
    earned = 0.0
    applicable = 0.0

    for row in text[start:end].splitlines():
        cells = [cell.strip() for cell in row.strip().strip("|").split("|")]
        if len(cells) < 4 or not re.fullmatch(r"[A-Z]\d+", cells[0]):
            continue
        if cells[3].upper() in {"N/A", "NA", "—"}:
            continue
        try:
            applicable += float(cells[2])
            earned += float(cells[3])
        except ValueError:
            continue
    return earned, applicable


def _check_history(name: str, text: str, current_round: int, total: float) -> list[str]:
    """Check that the round history is contiguous and ends at the headline round."""
    start = text.find("## Round history")
    rows = re.findall(
        r"^\|\s*(\d+)\s*\|\s*(\d{4}-\d{2}-\d{2})\s*\|\s*([\d.]+)/100\s*\|",
        text[start:],
        re.MULTILINE,
    )
    if not rows:
        return [f"{name}: round history has no parseable rows"]

    rounds = [int(row[0]) for row in rows]
    if rounds != list(range(1, len(rounds) + 1)):
        return [f"{name}: round history {rounds} is not the contiguous sequence 1..{len(rounds)}"]
    if rounds[-1] != current_round:
        return [f"{name}: headline is round {current_round} but history ends at round {rounds[-1]}"]
    if abs(float(rows[-1][2]) - total) > 0.05:
        return [f"{name}: latest history score {rows[-1][2]} does not match headline total {total:g}"]
    return []


def check_public_checkouts(checkouts_root: Path, registry: dict[str, Any]) -> list[str]:
    """Verify active public repository checkout roots and GitHub origins.

    Parameters: checkouts_root - directory containing the checkouts; registry - validated registry.
    Returns: the checkout problems, or an empty list when all checkouts agree.
    """
    print(f"checkouts_root={checkouts_root}, registry={registry}", file=sys.stderr)
    git = shutil.which("git")
    if git is None:
        problems = ["checkouts: Git is required for --checkouts-root"]
        print(problems, file=sys.stderr)
        return problems

    root = checkouts_root.resolve()
    problems = []
    active = set(registry["active_public"])
    for entry in registry["repositories"]:
        name = entry["name"]
        if name not in active:
            continue
        if not re.fullmatch(r"[A-Za-z0-9_.-]+", name) or name in {".", ".."}:
            problems.append(f"checkouts: {name!r} is not a valid GitHub checkout name")
            continue
        path = root / name
        if path.is_symlink():
            problems.append(f"checkouts: {name} is a symlink")
            continue
        if not path.is_dir():
            problems.append(f"checkouts: {name} checkout is missing at {path}")
            continue

        checkout = subprocess.run(
            [git, "-C", str(path), "rev-parse", "--show-toplevel"],
            capture_output=True, text=True, check=False,
        )
        if checkout.returncode or checkout.stdout.rstrip("\n") != str(path):
            problems.append(f"checkouts: {name} is not a Git checkout root")
            continue
        origin = subprocess.run(
            [git, "-C", str(path), "remote", "get-url", "origin"],
            capture_output=True, text=True, check=False,
        )
        canonical_origins = {
            entry["canonical_url"],
            f"git@github.com:{entry['full_name']}",
            f"ssh://git@github.com/{entry['full_name']}",
        }
        if origin.returncode or origin.stdout.strip().removesuffix(".git") not in canonical_origins:
            problems.append(f"checkouts: {name} origin does not match {entry['canonical_url']}")
    print(problems, file=sys.stderr)
    return problems


def check_stack_manifest(manifest: Path, registry: dict[str, Any]) -> list[str]:
    """Compare MT Stack's public components with the SEO registry by GitHub ID.

    Parameters: manifest - path to the MT Stack JSON manifest; registry - validated SEO registry.
    Returns: the differences, or an empty list when all manifest entries agree.
    """
    print(f"manifest={manifest}, registry={registry}", file=sys.stderr)
    try:
        components = json.loads(manifest.read_text(encoding="utf-8"))
    except (OSError, UnicodeError, json.JSONDecodeError) as error:
        problems = [f"MT Stack: cannot read manifest {manifest}: {error}"]
        print(problems, file=sys.stderr)
        return problems
    if not isinstance(components, list):
        problems = [f"MT Stack: expected a JSON list in {manifest}"]
        print(problems, file=sys.stderr)
        return problems

    by_id = {entry.get("id"): entry for entry in registry["repositories"]}
    active_public = set(registry["active_public"])
    seen: set[str] = set()
    problems = []
    fields = (
        ("name", "name"), ("source", "canonical_url"),
        ("branch", "default_branch"), ("visibility", "visibility"),
    )
    for index, component in enumerate(components, start=1):
        github_id = component.get("github_id") if isinstance(component, dict) else None
        if not isinstance(github_id, str) or not github_id:
            problems.append(f"MT Stack: entry {index} has an invalid github_id")
            continue
        if github_id in seen:
            problems.append(f"MT Stack: duplicate GitHub ID {github_id} at entry {index}")
            continue
        seen.add(github_id)

        entry = by_id.get(github_id)
        if entry is None:
            problems.append(f"MT Stack: unknown GitHub ID {github_id} at entry {index}")
            continue
        if entry["name"] not in active_public:
            problems.append(f"MT Stack: GitHub ID {github_id} is not active and public")
            continue

        for member_field, registry_field in fields:
            actual = component.get(member_field)
            expected = entry.get(registry_field)
            if member_field == "source" and isinstance(actual, str):
                actual = actual.removesuffix(".git")
            if not isinstance(actual, str) or not actual or actual != expected:
                problems.append(
                    f"MT Stack: {entry['name']} {member_field} does not match the registry"
                    f" (expected {expected!r})"
                )
    print(problems, file=sys.stderr)
    return problems


@traced
def run_checks(
    root: Path, checkouts_root: Path | None = None, stack_manifest: Path | None = None,
) -> list[str]:
    """Check registry files and optionally compare checkouts and the stack manifest.

    Parameters: root - SEO repository root; checkouts_root - checkout directory or None;
        stack_manifest - MT Stack JSON manifest or None.
    Returns: a list of check failures, or an empty list on success.
    """
    print(f"root={root}, checkouts_root={checkouts_root}, stack_manifest={stack_manifest}", file=sys.stderr)
    registry = parse_registry(root / "repositories.yaml")
    problems = check_registry(root, registry)
    if not problems:
        if checkouts_root is not None:
            problems += check_public_checkouts(checkouts_root, registry)
        if stack_manifest is not None:
            problems += check_stack_manifest(stack_manifest, registry)
    problems += check_agents_table(root, registry)
    problems += check_agents_private_table(root, registry)

    by_name = {entry.get("name"): entry for entry in registry["repositories"]}
    for scorecard in sorted((root / "scorecards").glob("*.md")):
        entry = by_name.get(scorecard.stem)
        if entry is None:
            problems.append(f"{scorecard.name}: no repositories.yaml entry claims this scorecard")
        problems += check_scorecard(scorecard, entry.get("canonical_url") if entry else None)

    log.info("checks finished with %d problem(s)", len(problems))
    print(problems, file=sys.stderr)
    return problems


def main(argv: list[str] | None = None) -> int:
    """Run the requested verification and report its exit status.

    Parameters: argv - command arguments, or None to read the process arguments.
    Returns: 0 on success or 1 when a consistency check fails.
    """
    print(f"argv={argv}", file=sys.stderr)
    parser = argparse.ArgumentParser(description="Verify the SEO registry and scorecards.")
    parser.add_argument(
        "--repo-root",
        type=Path,
        default=Path(__file__).resolve().parent.parent,
        help="Path to the seo_optimization repository root (default: this script's repository).",
    )
    parser.add_argument(
        "--checkouts-root", type=Path,
        help="Also check the physical paths and GitHub origins of active public checkouts under this directory.",
    )
    parser.add_argument(
        "--stack-manifest", type=Path,
        help="Also compare the specified MT Stack repositories.json with the SEO registry by GitHub ID.",
    )
    args = parser.parse_args(argv)

    problems = run_checks(args.repo_root, args.checkouts_root, args.stack_manifest)
    if problems:
        print(f"FAIL: {len(problems)} problem(s)")
        for problem in problems:
            print(f"  - {problem}")
        print(1, file=sys.stderr)
        return 1
    print("OK: registry, active AGENTS.md tables, and every scorecard are consistent")
    if args.checkouts_root is not None:
        print("OK: active public checkout paths and GitHub origins match the registry")
    if args.stack_manifest is not None:
        print("OK: MT Stack manifest entries match the registry")
    print(0, file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
