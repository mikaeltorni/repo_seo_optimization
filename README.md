# repo_seo_optimization — Repository SEO Scorecards

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/repo_seo_optimization)](https://github.com/mikaeltorni/repo_seo_optimization/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/repo_seo_optimization)](https://github.com/mikaeltorni/repo_seo_optimization/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/repo_seo_optimization)](https://github.com/mikaeltorni/repo_seo_optimization/issues)

GitHub repository SEO scorecards track topics and README evidence, with a Python checker for inventory and score consistency.

The registry covers repositories that are public on Mikael Törni's GitHub
or are listed in the MT Stack manifest. Scorecards live here alongside the
SEO audit evidence.

## Requirements

- Python 3 and git; the GitHub CLI (`gh`) for verifying GitHub inventory snapshots
- Runs on any Linux; developed and run on Ubuntu 24.04.5 LTS (x86_64)

## Quickstart

Clone this repository and check its registry and scorecards:

```bash
git clone --depth 1 https://github.com/mikaeltorni/repo_seo_optimization.git
cd repo_seo_optimization
python3 scripts/check_scorecards.py
```

## Current inventory

`repositories.yaml` records the verified inventory and which repositories
receive continuous review. Private MT Stack components require the owner's
approval for continuous review.

Browse the [repositories tagged
`mt-stack` on GitHub](https://github.com/search?q=user%3Amikaeltorni+topic%3Amt-stack+is%3Apublic+fork%3Atrue&type=repositories).
The [published MT Stack manifest](https://github.com/mikaeltorni/mt_stack/blob/master/repositories.json)
lists every component by name, GitHub ID, URL, and branch.

Each scorecard is stored as `scorecards/<current-repository-name>.md`. The
immutable GitHub repository ID in `repositories.yaml` is the identity key used
to correlate a renamed repository without losing its scorecard history.

## Verify a renamed checkout

Check GitHub's immutable ID before moving a checkout or reusing its scorecard.
The same ID under a new name is a rename. A different ID identifies a separate
repository, even when both projects share history. Keep any archive under its
own name.

For example, from the directory that holds the checkouts:

```bash
gh repo view mikaeltorni/mt_stack --json id,name,url,isPrivate,isArchived,isFork,defaultBranchRef
test -d mt_stack && test ! -L mt_stack
git -C mt_stack remote get-url origin
```

Compare the GitHub identity and default branch with [the SEO registry](repositories.yaml).
For an MT Stack component, also check the name, source URL, GitHub ID, and
branch in the [MT Stack manifest](https://github.com/mikaeltorni/mt_stack/blob/master/repositories.json).
The physical directory should match GitHub's current name exactly, and
`origin` should point to the same repository. SSH and HTTPS URLs are both
valid. Linked Git worktrees can use task-specific directory names.

Before moving the primary checkout, finish or pause work using it, check that
the destination is free, and record its linked worktrees with
`git worktree list --porcelain` from the primary checkout. After moving the
physical directory, run the following from the directory that holds the
checkouts. Substitute the current GitHub name for `mt_stack` when needed.

```bash
git -C mt_stack worktree repair
git -C mt_stack worktree list --porcelain
git -C mt_stack remote get-url origin
git -C mt_stack remote get-url --push --all origin
```

Compare the worktree paths, branches, and commit IDs with the earlier list.
Run `git status --short` in each linked worktree to confirm it still opens and
shows its working changes. If either remote destination still uses the former
name, update that URL to the verified GitHub repository before using it.

Run the registry checker with Git installed to verify all active public
checkouts together. Replace the path with the directory that holds your
checkouts.

```bash
python3 scripts/check_scorecards.py --checkouts-root /home/mk/projects
```

This checks each expected directory and every effective Git `origin` fetch
and push URL against the registry on disk. A configured push URL can
still point to the former repository name after the fetch URL is corrected.
Use the GitHub identity check above when reconciling changes on GitHub.

Include `--stack-manifest` to verify every entry in the local MT Stack manifest
against the registry by GitHub ID. It checks each component's current name,
source URL, default branch, and public visibility.

```bash
python3 scripts/check_scorecards.py --checkouts-root /home/mk/projects --stack-manifest /home/mk/projects/mt_stack/repositories.json
```


To check that the local manifest includes exactly the published components,
save the public manifest from its current default-branch commit and use
`--stack-reference` with `--stack-manifest`.

```bash
stack_branch="$(gh repo view mikaeltorni/mt_stack --json defaultBranchRef --jq .defaultBranchRef.name)"
stack_head="$(gh api "repos/mikaeltorni/mt_stack/commits/$stack_branch" --jq .sha)"
stack_reference="$(mktemp)"
gh api -X GET repos/mikaeltorni/mt_stack/contents/repositories.json -f ref="$stack_head" --jq .content |
  base64 -d > "$stack_reference"
python3 scripts/check_scorecards.py --stack-manifest /home/mk/projects/mt_stack/repositories.json --stack-reference "$stack_reference"
```

The reference supplies only the expected GitHub IDs. The check reports missing
and unexpected IDs regardless of entry order. The registry still supplies the
expected name, URL, branch, and visibility for each local entry.

## Verify a GitHub inventory snapshot

With GitHub CLI access, save the public inventory and compare it with the
registry. The checker matches immutable GitHub IDs and reports missing
active entries, new public entries, and differences in names, URLs, default
branches, archive state, and fork state.

```bash
gh repo list mikaeltorni --visibility public --limit 1000 \
  --json id,name,nameWithOwner,isPrivate,isArchived,isFork,defaultBranchRef,url > /tmp/seo-github-public.json
python3 scripts/check_scorecards.py --github-inventory /tmp/seo-github-public.json
```

The check reads the saved snapshot. Follow [AGENTS.md](AGENTS.md) to verify
individual repositories on GitHub before reconciling changes.

## Operating model

1. Read [AGENTS.md](AGENTS.md) before doing any work.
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
python3 -m unittest discover -s tests  # Registry and scorecard validation tests
python3 scripts/check_scorecards.py --repo-root .  # Check an explicitly selected checkout
```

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

## Environment variables

The repository owns the `SEO_*` variables below. They are read from the
environment only; this repository has no installer and writes no variables
into shell rc files, `/etc/environment`, or systemd units.

| Variable | Meaning | Default | Where it is read/written |
| --- | --- | --- | --- |
| `SEO_LOG_LEVEL` | Level for the shared `seo` logger; `DEBUG` enables the `@traced` call trace. | `INFO` | `scripts/seo_logging.py` (`_configure_root`), used by every script via `get_logger` |
| `SEO_LOG_FILE` | When set (for example `1`), also mirror log records into `.log/seo_optimization.log` at the repository root. | unset (stderr only) | `scripts/seo_logging.py` (`_configure_root`) |

## Frequently asked questions

### Where are the repository scorecards?

Look in [scorecards](scorecards/) for the current GitHub repository name.
The [registry](repositories.yaml) maps the immutable GitHub ID to that file.

### How do I verify a scorecard change?

Run the checker from the repository root using the [quickstart](#quickstart).
It checks the registry, rubric arithmetic, and round history.

### What happens when a repository is renamed?

The registry keeps the same GitHub ID, records the previous name, and moves
the scorecard to the new name with its full round history.

### What does an SEO score measure?

It measures the repository evidence documented in the rubric. Search rankings
and AI citations need their own checks. See [what a score can establish](#what-a-score-can-establish).

### Does the score include local commits?

A public score uses the published default branch and live GitHub metadata.
A scorecard can also record a locally verified change awaiting publication.

## Migration history

The scorecards were originally tracked at `docs/seo-scorecard.md` in the
front-facing repositories. Their histories remain intact there; the removal is
performed as a new commit after each scorecard is added here. No existing
commits are rewritten, squashed, or deleted.

This repository is public. Pushes, directory submissions, and profile
changes require the owner's authorization; repository metadata changes are
tracked separately from commits and verified after application.
