# SEO Scoring and Audit Process

Back to the [repo_seo_optimization README](../README.md).

How an audit round works, what a score means and what the checker enforces.

## Operating model

1. Read [AGENTS.md](../AGENTS.md) before doing any work.
2. Re-discover `mikaeltorni`'s public repositories from GitHub before editing the
   inventory; do not trust a stale local list.
3. Reconcile `repositories.yaml` by immutable repository ID against GitHub
   and the MT Stack manifest. Keep scorecards and related documentation only
   for repositories that meet either eligibility criterion. Archived public
   repositories keep their scorecards and exit continuous review.
4. Audit each active repository using the shared GitHub SEO rubric and record
   fresh evidence in its scorecard.
5. Improve one repository at a time in a task worktree, verify the result, and
   commit each scorecard update separately.
6. Run the consistency checker before committing, and fix everything it reports.

## What a score can establish

The score measures the rubric's documented repository evidence. It is an
internal improvement checklist, not a search ranking, an indexing report, or a
prediction that an AI answer will cite the project. A full score still needs
separate visibility checks. Google says even technically eligible pages are not
guaranteed to be indexed or served, and its AI search features require an
indexed page eligible for a snippet. OpenAI identifies `OAI-SearchBot` as the
crawler used for ChatGPT search results. GitHub controls the hosting and crawler
settings for repository pages; this workflow does not add a site, `robots.txt`,
or `llms.txt` to individual repositories.

For each public repository, record the date, exact query, search engine, result
URL, and observed snippet or citation when checking its canonical GitHub URL.
Check an anonymous request to the canonical URL, a name query, and a specific
task query. A missing result is an observation, not proof of a permanent block;
repeat the check after substantive updates have had time to be discovered.
Evaluate AI answers with the same exact-query and cited-URL record. Improve
the README, About description, topics, and truthful links when a result is
unclear; do not invent activity or keyword-stuff to chase a score.

Audits for private MT Stack components use authenticated GitHub access. A
scorecard records the measured commit and any local release work so maintainers
can tell which changes GitHub serves. Visibility changes belong to the owner.

Public audits measure content at the published default-branch commit and
check GitHub About, topics, and homepage fields directly. A local README
commit can document verified improvements while the public score still
reflects the version GitHub serves.

Sources: [GitHub topic visibility](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/classifying-your-repository-with-topics),
[Google indexing requirements](https://developers.google.com/search/docs/essentials/technical),
[Google AI search eligibility](https://developers.google.com/search/docs/appearance/ai-features),
and [OpenAI crawlers](https://developers.openai.com/api/docs/bots).

## Verifying a round

`scripts/check_scorecards.py` enforces the invariants `AGENTS.md` requires, so a
round is never committed on an unverified number. It checks that

- each immutable GitHub repository ID occurs once,
- each registry entry's repository name, owner/name, and canonical GitHub URL
  agree,
- every registry entry has its required keys and an existing scorecard whose
  path matches the repository's current name,
- `active_public_repositories` equals the set of public, non-archived,
  continuously reviewed entries, and every inactive entry states why,
- the `AGENTS.md` active table mirrors that same list,
- each scorecard keeps all six required sections and a canonical URL matching
  the registry, and
- each scorecard's rubric rows sum to its headline earned and applicable totals,
  the normalized score follows from them, and the round history is a contiguous
  sequence ending at the headline round.

```bash
python3 scripts/check_scorecards.py    # exits non-zero and lists every problem
cargo test                             # Registry and scorecard validation tests
python3 scripts/check_scorecards.py --repo-root .  # Check an explicitly selected checkout
```

The command builds the Rust checker from `src/` when needed and then runs it.
Diagnostics go to stderr; stdout carries only the report. Set
`SEO_LOG_LEVEL=DEBUG` for the call trace, or `SEO_LOG_FILE=1` to mirror records
into `.log/`.

### `check_scorecards.py` flag reference

| Flag | Effect |
| --- | --- |
| *(none)* | Verify the registry and scorecards of this checkout; exit 1 and list every problem on failure. |
| `--repo-root PATH` | Verify a different checkout (default: this script's repository root). |
| `--checkouts-root PATH` | Additionally check physical paths and effective GitHub fetch/push destinations for active public checkouts. |
| `--stack-manifest PATH` | Additionally compare an MT Stack `repositories.json` with this registry by immutable GitHub ID. |
| `--github-inventory PATH` | Additionally compare a `gh repo list --json …` snapshot with the registry by GitHub ID. Requires `gh` authentication. |
| `--stack-reference PATH` | Require `--stack-manifest` to contain the same GitHub IDs as this reference manifest (errors without `--stack-manifest`). |

### Registry and scorecard format

`repositories.yaml` (`schema_version: 1`) holds the owner, `inventory_checked_on`
date, `discovery_command`, the `active_public_repositories` and
`active_private_repositories` lists, and one entry per repository with immutable
GitHub `id`, `name`, `full_name`, `visibility`, `url`, `default_branch`, and
`rename_history`. Each `scorecards/<repo-name>.md` must keep the six required
sections — `## Keyword model`, `## Criteria`, `## Not applicable`, `## Penalties`,
`## Pending user actions`, `## Round history` — with rubric rows summing to the
headline totals and a contiguous `Round history` ending at the headline round.
Evidence files live under `evidence/` named `YYYY-MM-DD-<repo>-<topic>.md`.

## Migration history

The scorecards were originally tracked at `docs/seo-scorecard.md` in the
front-facing repositories. Their histories remain intact there; the removal is
performed as a new commit after each scorecard is added here. No existing
commits are rewritten, squashed, or deleted.

This repository is public. Pushes, directory submissions, and profile
changes require the owner's authorization; repository metadata changes are
tracked separately from commits and verified after application.
