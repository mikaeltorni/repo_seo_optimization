# mt_stack release-preparation evidence — 2026-10-25

This is a private maintenance evidence refresh for the hub's README roadmap.
The owner requested a portfolio scan and proposals before further implementation.
It is not a completed SEO scorecard round, a search-indexing audit, or permission
to publish. Existing scorecard scores and round histories are unchanged.

## Initialization reconciliation

Executed `gh repo list mikaeltorni --visibility public --limit 1000 --json
id,name,nameWithOwner,isPrivate,isArchived,isFork,defaultBranchRef,url,description`,
then `gh repo view OWNER/NAME` with those same fields for each of the 10 results.
Compared immutable IDs, names, URLs, branches, fork and archive states with
`repositories.yaml`: no additions, renames, deactivations or reactivations.
Only `inventory_checked_on` changes. Continuous-review membership is unchanged.

Public repositories: `programming_prompts`, `FluxImageGenerationAgentSystem`,
`linux_taskbar_window_count`, `linux_automatic_window_tiling`, `coding_tools`,
`prompt_engineering_for_software_development`, `luna_prompts_contest_solutions`,
`prompt_challenge_generator`, `codex` (fork of `openai/codex`), and
`linux_taskbar_monitor`. Branches match the current registry.

## Hub identity and publication boundary

`gh api repos/mikaeltorni/mt_stack` returned numeric ID `1430039499`, immutable
node ID `R_kgDOVTyryw`, private visibility, default branch
`feat/mt_stack_public-linux-stack`, null description/homepage, and empty topics.
Local delivery uses `master`; the remote branch setting is a separate pending
owner decision. GitHub pushed_at was `2026-10-23T12:25:54Z`.

`gh api repos/mikaeltorni/mt_stack/commits/feat/mt_stack_public-linux-stack`
resolved to `00c0c157c4e4a0e86aadde8450f4d150e5e133e5`, committed
`2026-10-22T16:37:41Z`, subject `docs: document stack usage and Codex fork differences`.
The API's current default-branch history still includes `812d011`, whose
`repositories/` tree contains private CLI/framework snapshots. The current local
tree removes these snapshots; the history does not. Never make that existing
remote public or push this history as a release without an explicitly approved
history cleanup or reviewed clean-history release.

## Local README change and verification

Hub task commit `0a7aada7f6def7a4ca562cea9aa75449d9bc2d54`, merged into local
`master` by `64a4b05`, adds a planned-project roadmap for the 19 private candidates
in `installation_scripts/scripts/repository_manifest.sh` outside the five active
public hub owners. It names purpose and preparation gates without private clone
links, active registry changes, source transfers, or release promises. GitHub
visibility was independently checked by numeric IDs this round.

Direct README checks passed for all 19 names, pending/private labeling, one H1,
MIT/disclaimer links and the retained history warning. `git diff --check` passed.
The hub's `bash tests/run_tests.sh` passed its five fixture runners and shell
syntax check. These tests install no desktop software.

The five active owner pages returned anonymous HTTP 200. API contents checks at
their published default-branch SHAs found root `install.sh` for window badges,
automatic tiling and resource monitoring, but not `programming_prompts` or
`codex`. Their prepared local installers are not served by a fresh public clone.
This is a release gate, not evidence that owner installation passed this round.

## Pending review

- Choose a reviewed clean-history hub release or authorize a specific history
  cleanup; do not flip the current private repository public.
- Decide when to publish verified owner changes. No push was performed.
- When a safe release exists, choose the remote default branch and write a
  concise About description explaining the AI development-workspace story.
- Re-run a full scored SEO audit on that release and verify the published
  default-branch graph through the normal fetch/graph procedure. The API history
  above is release-boundary evidence, not a scored I1 graph substitute.
- Do not enroll the hub or additional private repositories in continuous SEO
  review implicitly. No CI, site, profile, topics, About or visibility writes
  were made in this maintenance refresh.
