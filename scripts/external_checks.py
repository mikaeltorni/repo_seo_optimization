"""Compare the SEO registry with checkouts, MT Stack manifests, and GitHub snapshots."""

from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Any


def check_public_checkouts(checkouts_root: Path, registry: dict[str, Any]) -> list[str]:
    """Verify public checkout roots and their effective fetch and push destinations.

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
            [git, "-C", str(path), "remote", "get-url", "--all", "origin"],
            capture_output=True, text=True, check=False,
        )
        canonical_origins = {
            entry["canonical_url"],
            f"git@github.com:{entry['full_name']}",
            f"ssh://git@github.com/{entry['full_name']}",
        }
        fetch_urls = {url.removesuffix(".git") for url in origin.stdout.splitlines()}
        if origin.returncode or not fetch_urls or not fetch_urls <= canonical_origins:
            problems.append(f"checkouts: {name} origin does not match {entry['canonical_url']}")
            continue

        push_origin = subprocess.run(
            [git, "-C", str(path), "remote", "get-url", "--push", "--all", "origin"],
            capture_output=True, text=True, check=False,
        )
        push_urls = {url.removesuffix(".git") for url in push_origin.stdout.splitlines()}
        if push_origin.returncode or not push_urls or not push_urls <= canonical_origins:
            problems.append(f"checkouts: {name} origin push URL does not match {entry['canonical_url']}")
    print(problems, file=sys.stderr)
    return problems


def read_json_list(path: Path, label: str, artifact: str) -> tuple[list[Any], list[str]]:
    """Read a JSON list and report file or syntax errors.

    Parameters: path - input file; label - check name; artifact - kind of file.
    Returns: the parsed list and a list of input errors.
    """
    print(f"path={path}, label={label}, artifact={artifact}", file=sys.stderr)
    try:
        entries = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, UnicodeError, json.JSONDecodeError) as error:
        result = ([], [f"{label}: cannot read {artifact} {path}: {error}"])
    else:
        if isinstance(entries, list):
            result = (entries, [])
        else:
            result = ([], [f"{label}: expected a JSON list in {path}"])
    print(result, file=sys.stderr)
    return result


def read_stack_components(
    manifest: Path, label: str,
) -> tuple[dict[str, tuple[int, dict[str, Any]]], list[str]]:
    """Read manifest entries and index their valid identities.

    Parameters: manifest - MT Stack JSON file; label - label for diagnostics.
    Returns: unique GitHub IDs mapped to their entry positions and data, plus input errors.
    """
    print(f"manifest={manifest}, label={label}", file=sys.stderr)
    components, problems = read_json_list(manifest, label, "manifest")
    by_id = {}
    for index, component in enumerate(components, start=1):
        github_id = component.get("github_id") if isinstance(component, dict) else None
        if not isinstance(github_id, str) or not github_id:
            problems.append(f"{label}: entry {index} has an invalid github_id")
        elif github_id in by_id:
            problems.append(f"{label}: duplicate GitHub ID {github_id} at entry {index}")
        else:
            by_id[github_id] = (index, component)
    result = (by_id, problems)
    print(result, file=sys.stderr)
    return result


def check_stack_manifest(
    manifest: Path, registry: dict[str, Any], reference: Path | None = None,
) -> list[str]:
    """Compare MT Stack component identities and optionally check membership parity.

    Parameters: manifest - MT Stack JSON file; registry - validated SEO registry;
        reference - optional comparison manifest whose GitHub IDs define expected membership.
    Returns: the differences, or an empty list when the requested checks agree.
    """
    print(f"manifest={manifest}, registry={registry}, reference={reference}", file=sys.stderr)
    components, problems = read_stack_components(manifest, "MT Stack")
    by_id = {entry.get("id"): entry for entry in registry["repositories"]}
    active_public = set(registry["active_public"])
    fields = (
        ("name", "name"), ("source", "canonical_url"),
        ("branch", "default_branch"), ("visibility", "visibility"),
    )
    for github_id, (index, component) in components.items():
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
    if reference is not None and not problems:
        expected_components, problems = read_stack_components(reference, "MT Stack reference")
        if not problems:
            for github_id in sorted(expected_components.keys() - components.keys()):
                problems.append(f"MT Stack membership: missing GitHub ID {github_id}")
            for github_id in sorted(components.keys() - expected_components.keys()):
                problems.append(f"MT Stack membership: unexpected GitHub ID {github_id}")
    print(problems, file=sys.stderr)
    return problems


def check_github_inventory(snapshot: Path, registry: dict[str, Any]) -> list[str]:
    """Compare a public GitHub inventory snapshot with the SEO registry.

    Parameters: snapshot - GitHub repository JSON list; registry - validated registry.
    Returns: the differences, or an empty list when public identities agree.
    """
    print(f"snapshot={snapshot}, registry={registry}", file=sys.stderr)
    repositories, problems = read_json_list(snapshot, "GitHub inventory", "snapshot")
    if problems:
        print(problems, file=sys.stderr)
        return problems

    by_id = {entry.get("id"): entry for entry in registry["repositories"]}
    active_public = set(registry["active_public"])
    seen: set[str] = set()
    for index, repo in enumerate(repositories, start=1):
        github_id = repo.get("id") if isinstance(repo, dict) else None
        if not isinstance(github_id, str) or not github_id:
            problems.append(f"GitHub inventory: entry {index} has an invalid id")
            continue
        if github_id in seen:
            problems.append(f"GitHub inventory: duplicate GitHub ID {github_id}")
            continue
        seen.add(github_id)
        if repo.get("isPrivate") is not False:
            problems.append(f"GitHub inventory: snapshot contains a private repository or invalid visibility for {github_id}")
            continue
        if not isinstance(repo.get("isArchived"), bool) or not isinstance(repo.get("isFork"), bool):
            problems.append(f"GitHub inventory: {github_id} has invalid archive or fork state")
            continue
        default_branch = repo.get("defaultBranchRef")
        if not isinstance(default_branch, dict) or not isinstance(default_branch.get("name"), str) or not default_branch["name"]:
            problems.append(f"GitHub inventory: {github_id} has invalid defaultBranchRef")
            continue
        entry = by_id.get(github_id)
        if entry is None:
            if not repo["isArchived"]:
                problems.append(f"GitHub inventory: unregistered public GitHub ID {github_id}")
            continue
        observed = {
            "name": repo.get("name"),
            "full_name": repo.get("nameWithOwner"),
            "canonical_url": repo.get("url"),
            "default_branch": default_branch["name"],
            "visibility": "public",
            "archived": str(repo["isArchived"]).lower(),
            "is_fork": str(repo["isFork"]).lower(),
        }
        for field, value in observed.items():
            if not isinstance(value, str) or not value or value != entry.get(field):
                problems.append(
                    f"GitHub inventory: {github_id} {field} differs "
                    f"(GitHub {value!r}, registry {entry.get(field)!r})"
                )

    for github_id, entry in by_id.items():
        if entry["name"] in active_public and github_id not in seen:
            problems.append(f"GitHub inventory: active public GitHub ID {github_id} is missing")
    print(problems, file=sys.stderr)
    return problems
