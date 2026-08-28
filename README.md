# seo_optimization — Private SEO Scorecards

This local-only repository owns the continuous SEO and documentation scorecards
for Mikael Torni's public GitHub repositories. The scorecards are deliberately
kept out of the front-facing project repositories so those repositories remain
focused on their actual software, prompts, research, or examples.

## Current inventory

`repositories.yaml` is the machine-readable source of truth for the public
repositories that receive continuous review. It was checked against GitHub on
2026-08-28 and currently contains six active, non-archived public repositories.
Private, archived, or otherwise unavailable repositories remain in the
registry with their scorecards and history, but are excluded from the active
review list.

Each scorecard is stored as `scorecards/<current-repository-name>.md`. The
immutable GitHub repository ID in `repositories.yaml` is the identity key used
to correlate a renamed repository without losing its scorecard history.

## Operating model

1. Read [AGENTS.md](AGENTS.md) before doing any work.
2. Re-discover `mikaeltorni`'s public repositories from GitHub before editing the
   inventory; do not trust a stale local list.
3. Reconcile `repositories.yaml` by immutable repository ID. Add new public
   repositories, correlate renames, and retain scorecards for repositories that
   become private, archived, or unavailable.
4. Audit each active repository using the shared GitHub SEO rubric and record
   fresh evidence in its scorecard.
5. Improve one repository at a time in a task worktree, verify the result, and
   commit each scorecard update separately.

## Migration history

The scorecards were originally tracked at `docs/seo-scorecard.md` in the
front-facing repositories. Their histories remain intact there; the removal is
performed as a new commit after each scorecard is added here. No existing
commits are rewritten, squashed, or deleted.

This repository is local-only unless the owner explicitly authorizes a remote
creation or push. Never publish scorecards, metadata, directory submissions, or
profile changes on the owner's behalf.
