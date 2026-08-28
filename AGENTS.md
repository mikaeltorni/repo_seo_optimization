# SEO Optimization Repository Instructions

These instructions govern the local `seo_optimization` repository and every
SEO/documentation maintenance run it coordinates.

## Mandatory initialization reconciliation

At the start of every run, before reading a scorecard as current or editing any
repository, query GitHub for the owner's actual public inventory:

```bash
gh repo list mikaeltorni --visibility public --limit 1000 \
  --json id,name,nameWithOwner,isPrivate,isArchived,isFork,defaultBranchRef,url,description
```

For every result, use the immutable GitHub `id` as the identity key and verify
the current name, full name, URL, visibility, archived state, fork state, and
default branch with `gh repo view`. Compare that result with
`repositories.yaml` and reconcile it before any SEO work:

- A new, non-archived public repository is added to `repositories.yaml`, added
  to `active_public_repositories`, and receives a correctly named scorecard.
- A changed name or owner path is correlated by immutable `id`, not by the old
  slug. Update `name`, `full_name`, URL, default branch, and scorecard path as
  needed, while recording the prior name/path in `rename_history` and retaining
  the existing scorecard history.
- A repository that becomes private or archived is treated as inactive in
  exactly the same way: remove it from `active_public_repositories` and the
  active repository table, and mark it inactive in the registry. Retain its
  scorecard and complete history in this repository; never delete the
  scorecard.
- A repository that is temporarily unavailable is also removed from
  `active_public_repositories` and marked inactive in the registry; retain its
  scorecard and history.
- A repository that returns to the public, non-archived inventory, including an
  unarchived repository, is reactivated by the same immutable `id` and its
  retained scorecard is resumed.
- A repository must not be removed merely because its name changed. Do not
  rename, change visibility, archive, or delete a GitHub repository yourself.

After reconciliation, report additions, renames, deactivations, and
reactivations in the relevant registry commit. The active list is the set of
repositories that need continuous SEO review.

## Active public repositories at initialization

This table is the human-readable mirror of the `active_public_repositories`
list in `repositories.yaml`: the public, non-archived repositories that receive
continuous SEO review. It was checked against GitHub on 2026-08-28 and must be
updated in the same reconciliation commit whenever the public inventory
changes.

| Repository | Default branch | Scorecard |
| --- | --- | --- |
| `programming_prompts` | `master` | `scorecards/programming_prompts.md` |
| `FluxImageGenerationAgentSystem` | `master` | `scorecards/FluxImageGenerationAgentSystem.md` |
| `coding_tools` | `master` | `scorecards/coding_tools.md` |
| `prompt_engineering_for_software_development` | `main` | `scorecards/prompt_engineering_for_software_development.md` |
| `luna_prompts_contest_solutions` | `master` | `scorecards/luna_prompts_contest_solutions.md` |
| `prompt_challenge_generator` | `master` | `scorecards/prompt_challenge_generator.md` |

## Inactive repositories retained for history

These repositories keep their scorecards and complete round history here, but
are excluded from continuous review until they return to the public,
non-archived inventory under the same immutable GitHub `id`.

| Repository | Reason | Scorecard |
| --- | --- | --- |
| `scripts` | Private repository | `scorecards/scripts.md` |
| `pxpipe` | Archived fork of `teamchong/pxpipe` | `scorecards/pxpipe.md` |
| `ARC-AGI-3-Agents` | Archived fork of `arcprize/ARC-AGI-3-Agents` | `scorecards/ARC-AGI-3-Agents.md` |

## Scorecard ownership and layout

- Scorecards belong only in this repository under `scorecards/`; never recreate
  `docs/seo-scorecard.md` in a front-facing repository after migration.
- Use the current repository name in the scorecard filename. If a rename occurs,
  move the scorecard within this repository in the same migration and preserve
  its complete `## Round history`.
- Every scorecard must retain the exact GitHub SEO sections: Keyword model,
  Criteria, Not applicable, Penalties, Pending user actions, and Round history.
- Every round must be freshly measured. Never copy a score forward without
  rerunning the metadata, link, structure, health, registry, and activity checks.
- Record zero penalties explicitly. Use N/A only with a concrete reason.

## Continuous integration is out of scope

Never add continuous integration to an audited repository. Do not create
`.github/workflows/`, do not add a CI badge, and do not treat a missing pipeline
as an SEO gap — CI is opt-in and only the owner requests it, per repository, in
the task itself. The rubric reflects this: the `E` section scores License (3),
Community files (2), Templates (2), and Community Standards (3), with no CI row.

Where a repository already had CI before this project touched it, leave that
workflow alone; it simply earns no rubric points. Community trust files
(`LICENSE`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, issue and
pull-request templates) remain in scope and are still scored, except where the
per-repository exclusions below say otherwise.

## Static docs sites are out of scope

Never add a static docs site or its supporting files to an audited repository.
Concretely, do not create — and do not restore — any of:

- `docs/index.html` or any other HTML page,
- `sitemap.xml` or `robots.txt` anywhere in the tree,
- `_config.yml`, Jekyll/Pages scaffolding, or a GitHub Pages deployment,
- README badges or links that point at a `github.io` site.

`llms.txt` goes with them. The owner does not want it at the repository root
either, so it is deleted wherever it exists and never recreated.

These repositories are read on GitHub itself. A published site is not an SEO
gap here. The whole `F` section (10 points: published site, titles and
descriptions, share cards, crawlability, structured data) is scored
`N/A — static docs site out of scope by owner policy` and dropped from the
normalized total. Never enable GitHub Pages for the owner's repositories.

## `llms.txt` is out of scope

The owner does not want an `llms.txt` in any repository — not under `docs/` and
not at the repository root. Never add or restore one. The README and the About
text carry the definitional sentence on their own, so rubric row `D2`
(`llms.txt`) is scored `N/A — llms.txt out of scope by owner policy` and the
normalized total is computed without it. Row `D3` (definitional sentence) stays
in scope and is evidenced from the README and the About text only; never cite
`llms.txt` as evidence for it.

Diagrams and images that the README embeds (for example `docs/*.svg` and a
`social-card.png` used as the repository social preview) are repository assets,
not a site — keep them.

## Every audited repository carries this rule in its own `AGENTS.md`

An agent invoked inside a single front-facing repository never reads this file,
so each active public repository must ship an `AGENTS.md` that states the
no-docs-site rule (including no `llms.txt`), the no-CI rule, and that repo's own
exclusions. Create it where it is missing and keep it in sync with this file
whenever the policy here changes; `AGENTS.md` in a front-facing repository is
project documentation, not a scorecard, and stays in that repository.

## Community trust files are per repository

`CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, and `SECURITY.md` are wanted in every
active public repository **except** the thesis artifact below. This repository
owns that decision for the whole SEO flow: do not remove community files from a
maintained project, and do not add them back to an excluded one.

| Repository | Community files |
| --- | --- |
| `programming_prompts` | Keep |
| `FluxImageGenerationAgentSystem` | Keep |
| `coding_tools` | Keep |
| `luna_prompts_contest_solutions` | Keep |
| `prompt_challenge_generator` | Keep |
| `prompt_engineering_for_software_development` | Excluded — see below |

## Per-repository exclusions

`prompt_engineering_for_software_development` is a finished Bachelor's thesis
artifact, not a maintained open-source project. It does not accept
contributions, so `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, and
the `.github/` issue and pull-request templates are removed there and must not
be added back, and its rubric rows `E2` (Community files), `E3` (Templates),
and `E4`
(Community Standards, to the extent it depends on those files) are scored
`N/A — archived thesis artifact, not accepting contributions`. The README keeps
no `## Contributing` section for the same reason. Its README must
not cross-link `prompt_challenge_generator`; that project is unrelated to the
thesis.

## Editing front-facing repositories

When an active public repository needs improvement:

1. Read its `AGENTS.md` and `CLAUDE.md` first, if present.
2. Work in `/home/mk/projects/.worktrees/` on a task-specific branch such as
   `docs/seo-<topic>-<date>`; prove the worktree path and branch before editing.
3. Audit the actual code entry points, manifest, CLI/API surface, README, and
   existing public metadata before writing claims.
4. Make one focused, truthful improvement at a time; verify commands and links.
5. Commit in the task worktree, merge into the repository's local default branch
   with `git merge --no-ff`, and leave the remote untouched unless explicitly
   authorized.

The front-facing repository's deletion of its old scorecard is a separate
commit whose message must say that the scorecard moved to `seo_optimization`.
Do not rewrite the front repository's history. The deletion commit preserves all
earlier scorecard commits in `git log --follow`.

## Adding and updating scorecards here

Add or migrate scorecards one at a time. Each scorecard gets its own commit,
for example:

```text
docs(scorecard): add programming_prompts audit
```

Use a separate migration/removal commit in the source repository, for example:

```text
docs(seo): move scorecard to seo_optimization
```

Before committing a scorecard, run the checker and fix everything it reports:

```bash
python3 scripts/check_scorecards.py
```

It verifies that the file path matches `repositories.yaml`, that the rubric rows
sum to the headline score, that the normalized total follows from them, and that
the history is a contiguous sequence ending at the current round. The checker
cannot judge evidence: confirm separately that every evidence cell comes from a
measurement taken in the current audit.

## Safety and publication boundary

This repository is intended to remain local/private. Never push it, create a
remote, publish a docs site, submit directory listings, edit the owner's profile,
or send external messages without explicit authorization in the current task.
Remote About descriptions/topics are separate metadata writes; record them and
verify them, but do not infer permission to publish repository history.
