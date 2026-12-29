# SEO Optimization Repository Instructions

These instructions govern the local `repo_seo_optimization` repository and every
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
`repositories.yaml` and reconcile it before any SEO work. Repository-specific SEO material belongs
here only if the repository is public on the owner's GitHub or is a component of
MT Stack. Verify MT Stack membership by GitHub ID against its current
`repositories.json`.

- A new, non-archived public repository is added to `repositories.yaml`, added
  to `active_public_repositories`, and receives a correctly named scorecard.
- A changed name or owner path is correlated by immutable `id`, not by the old
  slug. Update `name`, `full_name`, URL, default branch, and scorecard path as
  needed, while recording the prior name/path in `rename_history` and retaining
  the existing scorecard history.
- A public repository that becomes archived is removed from the active list
  and table and marked inactive in the registry. Retain its scorecard.
- A repository that becomes private and is outside MT Stack is removed from
  the registry, scorecards, and related documentation and evidence. A private
  MT Stack component remains eligible and requires explicit owner approval
  for continuous review.
- If GitHub is temporarily unavailable, verify eligibility when access returns
  before removing repository material. Suspend review until then.
- Reactivate an eligible repository by immutable ID when it resumes continuous
  review. Recover earlier scorecard history from Git if needed.
- Correlate renames by immutable ID. Visibility, archival, and repository
  deletion are owner actions.

Report inventory changes in the reconciliation commit. The combined
`active_public_repositories` and `active_private_repositories` lists identify
the repositories that receive continuous SEO review.

## Active public repositories at initialization

This table is the human-readable mirror of the `active_public_repositories`
list in `repositories.yaml`: the public, non-archived repositories that receive
continuous SEO review. It was checked against GitHub on 2026-12-15 and must be
updated in the same reconciliation commit whenever the public inventory
changes.

| Repository | Default branch | Scorecard |
| --- | --- | --- |
| `programming_prompts` | `master` | `scorecards/programming_prompts.md` |
| `FluxImageGenerationAgentSystem` | `master` | `scorecards/FluxImageGenerationAgentSystem.md` |
| `linux_taskbar_window_count` | `master` | `scorecards/linux_taskbar_window_count.md` |
| `linux_automatic_window_tiling` | `master` | `scorecards/linux_automatic_window_tiling.md` |
| `linux_codex_claude_code_setup` | `master` | `scorecards/linux_codex_claude_code_setup.md` |
| `linux_codex_token_counter_dep` | `master` | `scorecards/linux_codex_token_counter_dep.md` |
| `linux_codex_claude_code_tts_announcements` | `master` | `scorecards/linux_codex_claude_code_tts_announcements.md` |
| `coding_tools` | `master` | `scorecards/coding_tools.md` |
| `prompt_engineering_for_software_development` | `main` | `scorecards/prompt_engineering_for_software_development.md` |
| `luna_prompts_contest_solutions` | `master` | `scorecards/luna_prompts_contest_solutions.md` |
| `prompt_challenge_generator` | `master` | `scorecards/prompt_challenge_generator.md` |
| `codex` | `main` | `scorecards/codex.md` |
| `linux_taskbar_monitor` | `master` | `scorecards/linux_taskbar_monitor.md` |
| `linux_installations_setup` | `master` | `scorecards/linux_installations_setup.md` |
| `linux_configuration_setup` | `master` | `scorecards/linux_configuration_setup.md` |
| `linux_task_workspaces` | `master` | `scorecards/linux_task_workspaces.md` |
| `linux_active_monitor_placement` | `master` | `scorecards/linux_active_monitor_placement.md` |
| `linux_monitor_window_hotkeys` | `master` | `scorecards/linux_monitor_window_hotkeys.md` |
| `linux_hotkey_setup` | `master` | `scorecards/linux_hotkey_setup.md` |
| `linux_workspaces_setup` | `master` | `scorecards/linux_workspaces_setup.md` |
| `linux_hotkey_window_tools` | `master` | `scorecards/linux_hotkey_window_tools.md` |
| `linux_programming_setup` | `master` | `scorecards/linux_programming_setup.md` |
| `linux_window_selection_indicator` | `master` | `scorecards/linux_window_selection_indicator.md` |
| `linux_agent_command_center` | `master` | `scorecards/linux_agent_command_center.md` |
| `linux_installation_scripts_functions` | `master` | `scorecards/linux_installation_scripts_functions.md` |
| `mt_stack` | `master` | `scorecards/mt_stack.md` |
| `linux_taskbar_agentic_coding_cli_status_bar` | `master` | `scorecards/linux_taskbar_agentic_coding_cli_status_bar.md` |
| `linux_lmstudio_local_agents` | `master` | `scorecards/linux_lmstudio_local_agents.md` |
| `linux_luks_configuration` | `master` | `scorecards/linux_luks_configuration.md` |
| `linux_kitty_terminal_description` | `master` | `scorecards/linux_kitty_terminal_description.md` |
| `linux_coding_agents_status_bar` | `master` | `scorecards/linux_coding_agents_status_bar.md` |
| `linux_keyboard_workflows` | `master` | `scorecards/linux_keyboard_workflows.md` |
| `linux_discord_rich_presence` | `master` | `scorecards/linux_discord_rich_presence.md` |
| `linux_git_folder_counts` | `master` | `scorecards/linux_git_folder_counts.md` |
| `repo_seo_optimization` | `master` | `scorecards/repo_seo_optimization.md` |

## Active private repositories by explicit request

This table mirrors `active_private_repositories` in `repositories.yaml`.
Private MT Stack components require explicit owner approval for continuous
SEO review.

| Repository | Default branch | Scorecard |
| --- | --- | --- |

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

## Recent commit graph evidence is mandatory

Every scorecard round must inspect and record the published default-branch
commit graph. GitHub's `pushedAt` value alone is not enough to establish recent
activity: it does not show which commits are on the default branch, their
subjects, or their merge structure.

For each repository:

1. Read the current default branch from `gh repo view` and resolve its published
   head with `gh api repos/{owner}/{repo}/commits/{default-branch} --jq .sha`.
2. In a local clone, fetch that branch into its remote-tracking ref with
   `git fetch origin "refs/heads/$DEFAULT_BRANCH:refs/remotes/origin/$DEFAULT_BRANCH"`
   and compare `git rev-parse "origin/$DEFAULT_BRANCH"` with the GitHub API
   SHA. If no local clone exists, create a read-only clone in the shared
   `.worktrees/` project group first. Keep the GitHub head and any local-only
   commits distinct.
3. Capture the graph from the remote-tracking branch, not an ahead or stale
   local branch:

   ```bash
   git log --graph --oneline --date=short --no-decorate \
     --pretty=format:'%h %ad %s' -n 12 "origin/$DEFAULT_BRANCH" \
     | sed 's/[[:space:]]*$//'
   ```

4. Put the captured command and output in a
   `### Recent default-branch commit graph (I1 evidence)` subsection directly
   below the Criteria table, keeping it inside `## Criteria` so scorecards keep
   their required top-level sections. The I1 Evidence cell must point to this
   graph and name the published HEAD's short SHA, date, and subject; include
   `pushedAt` as a separate supporting measurement.
5. Recheck the GitHub API SHA before committing the scorecard. If the default
   branch moved during the audit, refresh the graph and affected evidence first.

The checker validates registry paths, score arithmetic, and history, but does
not verify that the commit graph is present or current. Before committing, read
the graph subsection and independently confirm its head matches GitHub; do not
treat a passing checker as activity evidence.

## README activity badges are separate from commit graph evidence

During every audit, inspect the published README opening and record B3
separately from I1's commit graph. Every repository in the verified public
GitHub inventory, including forks, must have one badge block near the README
opening with these three informational badges: Last commit, Commit activity,
and Issues. Apply the same requirement to a private MT Stack component after
the owner explicitly requests its SEO review.

Use the repository's current name and default branch in each destination link:

```markdown
[![Last commit](https://img.shields.io/github/last-commit/OWNER/REPO)](https://github.com/OWNER/REPO/commits/DEFAULT_BRANCH)
[![Commit activity](https://img.shields.io/github/commit-activity/m/OWNER/REPO)](https://github.com/OWNER/REPO/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/OWNER/REPO)](https://github.com/OWNER/REPO/issues)
```

Add the block when a repository is missing it. Keep the README's total badge
count within the rubric's 2–6 badges, and fetch every badge image URL and
destination link to confirm both resolve. Never add a CI or build-status badge.

Measure B3 against the published default-branch README at its recorded SHA.
Use the README for B3 evidence and the published commit graph for I1 evidence.
If the block exists only in a local default branch, keep the published score
unchanged and record the exact `git push` command under the scorecard's Pending
user actions until GitHub serves that commit.

## Continuous integration is out of scope

Never add continuous integration to an audited repository. Do not create
`.github/workflows/`, do not add a CI badge, and do not treat a missing pipeline
as an SEO gap — CI is opt-in and only the owner requests it, per repository, in
the task itself. The rubric has no CI row. Under the owner-wide community-file
policy below, E2 (Community files), E3 (Templates), and E4 (Community
Standards) are N/A for every public repository in this inventory.

Where a repository already had CI before this project touched it, leave that
workflow alone; it simply earns no rubric points.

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

## Central ownership of this policy

This repository is the single source of truth for SEO and
discoverability policy, audit workflows, scorecards, and target-repository
cleanup rules. Do not copy SEO-only instructions into a target repository's
`AGENTS.md`, including rules about static docs sites, `llms.txt`, repository
assets, CI, community files, scorecards, or similar owner-wide policy. Target
repositories' `AGENTS.md` files must contain only project-local behavior and
instructions; the SEO worktree and scorecards here record and apply the
owner-wide policy.

## Community and contribution files are out of scope for every public repository

Do not add or restore any of these files in any public repository in this
inventory, whether active or archived:

- `CONTRIBUTING.md`
- `CODE_OF_CONDUCT.md`
- `SECURITY.md`
- `.github/ISSUE_TEMPLATE/`
- `.github/PULL_REQUEST_TEMPLATE.md` or equivalent pull-request templates

They are not required for the owner's public reference, research, prompt,
fork, or tool repositories. Remove existing copies when applying this policy
to a repository's local default branch. Keep `LICENSE`, `CITATION.cff`, and
other project-specific reuse or citation metadata. Score E2, E3, and E4 as
`N/A — community and contribution files are out of scope by owner policy` and
record the reason in each scorecard's `Not applicable` section. The thesis
repository remains closed to contributions, but it is no longer the only
repository with this exclusion.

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
commit whose message must say that the scorecard moved to `repo_seo_optimization`.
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
docs(seo): move scorecard to repo_seo_optimization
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

This repository is public. Never push changes, create a remote, publish a docs
site, submit directory listings, edit the owner's profile,
or send external messages without explicit authorization in the current task.
Remote About descriptions/topics are separate metadata writes; record them and
verify them, but do not infer permission to publish repository history.

## Installer performance

This repository has no installer. For targeted scorecard checks with
`python3 scripts/check_scorecards.py`, reuse prerequisites only after
verifying them. If detection fails or finds missing, stale or uncertain
inputs, refresh and verify them before continuing. Honor explicit updates.

Batch compatible targets per Cargo workspace and profile in
one `cargo build --locked` invocation. Let Cargo schedule jobs and reuse
its cache. Show progress and lock waits on stderr, keeping stdout clean.
Measure link-time optimization costs before changing release settings.

Verify clean, repeated and overlapping checks in isolation. Inspect shared
build directories and final outputs. Simulate detection and build failures
to confirm stale artifacts cannot mask errors.

## First use and consistency across repositories

Apply these checks during documentation and SEO reviews. Respect the requested
scope. Fix confirmed issues in the repository that owns the behavior when
edits are authorized. Keep published scores tied to published evidence.

- Follow the README as a newcomer in a clean environment. Start with a safe,
  copyable example and an observable result. Explain prerequisites, downloads,
  permissions, defaults, cancellation, recovery, update and removal limits
  before the steps where they matter.
- Compare help, menus, examples and guides with actual commands and settings.
  Check links and anchors. Across related repositories, verify names, branches,
  component IDs, environment variables, prerequisite providers and clean versus
  repeat installs. Exercise the standalone and aggregate paths in isolation.
- Link readable architecture and dependency diagrams from the README when
  readers need to understand several parts. Prefer GitHub Mermaid. Show the
  direction of each dependency and distinguish optional integrations. Check
  the diagram against source and manifests when either changes.
- Inspect installer stdout and stderr separately. Keep ordinary output short
  with useful progress, warnings, prompts and actionable failures. Put detailed
  diagnostics behind an opt-in flag such as `--verbose`. Check that it preserves
  machine-readable output, exit codes and secret handling.
- Record dated evidence here with the tested revisions, environment, commands,
  actual results and gaps. Separate local and published versions, previews and
  installs, detection and observed behavior. When defaults change, compare the
  exact selections and label older runs with their original scope.

## Manual to-do list for the user

End each review with a short, prioritized checklist printed in the reply.
Include only outstanding actions that need the user’s access, judgment or
explicit approval, plus work they asked to defer. For each item, name the
repository, what to do and how to tell it is done. Combine duplicate items
across repositories. Say when no manual action remains.

For visual tools, identify useful screenshots and a short demonstration
video, with the exact view or interaction to capture and any private data
to hide. Leave capture, release management, tagging and publication to the
user unless explicitly requested. Include relevant release decisions and
missing real-device checks. Do not generate a separate TODO file or issue.
Keep required scorecard evidence and Pending user actions in their usual
sections. Never list completed work as a manual task.
