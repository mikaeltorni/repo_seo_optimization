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


## Installer lifecycle follow-up — local delivery complete

This section supersedes the earlier implementation status above. The subsequent
owner request authorized the legal/installer/menu repairs. It did not authorize
publishing, repository extraction or a scored SEO audit. The fresh measurements
and exact local commit hashes are saved in
[mt-stack-installer-parity.json](2026-10-25-mt-stack-installer-parity.json).

Re-ran the required public inventory command and `gh repo view` for every public
result, comparing all immutable IDs, names, full names, URLs, branches, archive
states and fork flags with the existing registry. All ten public entries match;
no additions, renames, deactivations or reactivations. Rechecked twenty private
candidate/framework identities plus the private hub. The five active hub links
remain public. The roadmap now includes the CPU-only Whisper owner and names
all twenty private candidate/framework projects without active private links.
Continuous-review membership and scorecard scores/histories are unchanged.

Delivered changes are committed and merged locally in 24 application/setup
owners, the shared framework and the hub. The hub restores shared aggregate
multi-selection and nested configuration, with matching CLI installation,
reconfiguration, detection, export and removal. Qualified component assignments
preserve exact per-owner selections. Whole-plan validation precedes mutation.
The original `installation_scripts` component/manifest integration remains
compatible (43 retained checks passed).

Nineteen private candidate installers and four public shared-support owners use
the licensed, content-addressed generated subset. Window Count retains its
compatible native adapter. A fresh support bootstrap needs no private download,
sibling or prefilled cache; development overrides remain available. This is an
installer-library distribution repair; owner-specific runtime, model, provider
and desktop dependencies still need their own release review.

Phrase Automation retains the full MIT grant and a separate compatible
DISCLAIMER.md, with its private visibility preserved. No user Notes data was
changed. Other installer repairs are backed by saved public regressions:

| Demonstrated failure | Delivered correction and verification |
| --- | --- |
| Unknown selections reached core setup | Complete parser and shared converted-ID validation before core effects. |
| Strict Bash cancellation exited unsuccessfully | Guarded terminal return capture; real PTY cancellation/install/removal checks. |
| Phrase captured menu output as IDs | Shared ready-array plan; accepted menu actions match the CLI. |
| Log pipes hid TTY menus and allowed defaults to run | Plan before piping output; cancellation skips deployment and power intent. |
| Export truncated redirected caller output | Existing-stream export; preserved-prefix JSON regression. |
| Detector diagnostics polluted JSON/state protocol | Detector stderr routing with preserved exit status. |
| Status previews built helpers during discovery | Existing-binary query paths; fresh-home tool traps prove no build effects. |
| Native adapters accepted conflicting selectors or drifted in state spelling | Complete grammar/installed-absent contract, state-preservation and CLI/menu parity fixtures. |

The framework retained suite passed 215 tests. The hub's eight-check runner,
focused owner suites, public terminal fixtures and generated-file provenance
checks passed. Every root README now documents its public forms, useful inputs,
framework resolution, empty/core-only behavior and removal limits. Receipt-only
removal is documented where an owner has no reversible callback. Two unrelated
live README drafts were retained and their original bytes archived in their
task checkouts; their contents were not committed as this work.

The hub parser returns a selector and converted argument tuple; public dispatch
forwards it unchanged. Shared operations own validation/action execution. The
framework parser returns converted mode/config/auth and ready ID arrays; the
selection planner emits install/remove/cancel with ready apply/uninstall arrays.
Equivalent membership validation, selection planning and execution are shared
by menu and CLI paths. Native adapters preserve their own configuration owners.

This is isolated installer verification, not a fresh full OS/desktop VM audit.
LUKS checks were static; no real power helper or live extension-code reload ran.
The full Codex build was mocked. The focused Phrase installer suite passed;
four earlier unrelated Notes architecture assertions are not claimed repaired.
No model/evaluation prompt changes were made. Earlier VM results remain bound
to the earlier revisions described above.

GitHub's current private-hub default head was read again and is recorded in the
JSON. Its remote default branch differs from local `master`; this task did not
change either setting. The existing private-snapshot history blocker remains.
All new implementation/documentation commits remain local. No push, publication,
visibility change, history rewrite, profile/About/topic write, directory
submission, CI/site addition or enrollment was performed. No new SEO score is
claimed. Once a reviewed safe release is authorized and published, remeasure
its actual published README, metadata and default-branch graph under the full
SEO workflow.


### Final original-chain discovery repair

The final audit found that the original orchestrator's source probe recognized
only the literal `component_main` name. Owners using the complete shared early
router were therefore treated as atomic, even though they exposed the same safe
component commands. Saved `tests/check_router_discovery.py` first reproduced the
wrong public `cs_discover_and_select` result for routed and delegated wrappers.
The focused validator repair (`2913687`) recognizes `isc_route_readonly_args`
alongside the legacy entrypoint; docs (`1658a38`) explain the compatibility
boundary. Both commits are merged into local `installation_scripts/master`.

The same public regression now preserves exact IDs/default selections for routed,
delegated and legacy fixtures and proves atomic installers are never probed.
All 43 retained component/manifest tests passed again (8.54s). All nineteen real
private owner wrappers are recognized by a separate static discovery check;
none of those installers, including LUKS, was executed. The original README
draft remains byte-for-byte intact ahead of the new section; unrelated dependency
and manifest drafts remain uncommitted. Hub migration commit `cdf0d25` records
this final integration evidence.

Final verification after the interruption/resume completed successfully: the
framework retained suite passed 215 tests (13.70s), the hub terminal/lifecycle
runner passed, and the original-chain checks above passed. The completion audit
inspected 27 delivered project/framework/hub/orchestrator task tips, 24 exact
support packages, root READMEs, legal text and preserved user drafts. Its results
and current commit hashes are embedded in the private JSON evidence. No full
OS/desktop VM or LUKS execution is implied by these isolated checks.

The mandatory inventory query and every public `gh repo view` were repeated
before this supplementary maintenance commit. All ten public identities and
registry fields still match: zero additions, renames, deactivations or
reactivations. The hub and Phrase Automation remain private. Scores, round
histories and continuous-review membership remain unchanged. This refresh does
not publish, enroll, or score the hub.

## Git folder counts preparation on 2026-11-18

Reconciled all 10 public repositories by immutable ID and verified visibility,
default branch, archive/fork state and canonical URL. Continuous-review
membership and scorecards are unchanged. The hub's GitHub repository still
reports private visibility and remote default branch
`feat/mt_stack_public-linux-stack`.

The hub delivered its MIT/disclaimer initialization rule in `db09872` and
documented the local `linux_git_folder_counts` owner in `914de4e`. Its GitHub
endpoint returned HTTP 404 under the owner's authenticated account. The
active registry continues to require an actual public repository ID.

The owner passes `make check` with GTK 3/4 widgets under Xvfb, the GTK libraries
bundled with the GitKraken Classic Snap, GNOME Files list and grid rows, Git-ref
refresh, and installer lifecycle checks. A credential-free clone of the local
owner passed the standalone installer lifecycle. A second isolated fixture
served that owner from a local Git source and passed hub clone/reuse, component
selection, detection, reconfiguration and removal. The hub fixture suite
`bash tests/run_tests.sh` passed. These are local preparation checks.

## Private Git folder counts publication on 2026-11-19

The user authorized private publication of the standalone
`mikaeltorni/linux_git_folder_counts` owner. GitHub reports private visibility,
immutable ID `R_kgDOVznghw`, and default branch `master`. The verified initial
push was `b218cb4`. The hub documents this status in `3096eaf`.

Reconciled all ten public repository identities, branches, visibility, URLs,
and archive and fork states. The public inventory and active review membership
are unchanged.
