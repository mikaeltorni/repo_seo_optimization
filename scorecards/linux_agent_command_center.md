# SEO Scorecard — linux_agent_command_center

- Canonical URL: <https://github.com/mikaeltorni/linux_agent_command_center>
- Round: 7   Date: 2026-12-08   Score: 56.8/100 (48/81 raw, 2 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `a5c68101c4fa1cadf23091b476d1efa7c60264ed` on 2026-12-29. Public repository ID `R_kgDOSlSPLA`.
- The score and penalties reflect the dated round above. The 2026-12-29 publication check updates B3 and I1 evidence only.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | Linux coding-agent workspace | Launch, track and resume coding-agent sessions in per-project terminal workspaces. |
| Secondary | agent sessions, tmux, Codex CLI, Claude Code, provider wrappers, session tracking | Established concepts supported by the documented interface. |
| Long-tail | browse recent coding-agent sessions, resume a tracked agent in tmux, switch Codex accounts per project, check installer options, preserve native provider authentication | Concrete setup queries answered by the docs. |
| Confusable with | standalone Coding Agent CLI installers and terminal multiplexers | Distinguish the project using the command and scope from the README. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | Current GitHub About and the published README use the same definition: Agent Command Center is a Linux coding-agent workspace for launching, tracking, and resuming tmux sessions across projects and providers. | — |
| A2 | Topics | 4 | 4 | GitHub returned 11 relevant topics: ai-agents, automation, claude-code, codex, coding-agent-workspace, coding-agents, linux, python, session-management, terminal-workspace, tmux. Matches the published platform and implementation. | — |
| A3 | Homepage URL | 2 | 0 | The public GitHub About homepage field is empty. | Point it to the verified read-only installer preview. |
| A4 | Name fit | 3 | 1.5 | GitHub and the clean checkout use linux_agent_command_center. The H1 and command examples disambiguate Agent Command Center. | Keep the descriptive H1 and canonical Git path. |
| A5 | Social preview | 3 | 0 | GitHub usesCustomOpenGraphImage is false. No project social card was found in the published tree. | Prepare and set a reviewed social preview. |
| B1 | H1 | 3 | 3 | The rendered README has one H1: Agent Command Center — Linux coding-agent workspace. | — |
| B2 | Value proposition | 3 | 3 | The opening describes Linux coding-agent launch, tracking and resumption before the installation guide. | — |
| B3 | Badges | 2 | 1 | Scored round — Three opening badge images and destinations resolved. Last commit and commit-activity badges still display the December 5 snapshot, preceding this default head. Update on 2026-12-29 — At `a5c68101`, the README opening has Last commit, Commit activity and Issues. All three images and their three GitHub destinations returned HTTP 200. | — |
| B4 | Visual proof | 3 | 3 | The opening README includes a labeled Mermaid flow of launch, tracking and reopening. | — |
| B5 | Instant start | 2 | 1 | A new unauthenticated clone returned 18 components with bash install.sh --list-components. The published preview starts from an existing checkout. | Make the preview self-contained. |
| B6 | Navigation | 2 | 2 | The 3418-line README has useful navigation before the main examples. Its 5 distinct internal links match published heading IDs. | — |
| C1 | Required sections | 3 | 3 | Published sections explain requirements, install options, usage, configuration, FAQ and the MIT license. | — |
| C2 | Heading semantics | 3 | 1.5 | Rendered Markdown has 46 headings without skipped levels. Generic Usage and Configuration headings give little context. | Improve generic headings when editing those sections. |
| C3 | Keyword coverage | 3 | 1.5 | The headline, opening definition, and feature headings use Linux coding-agent workspace plus tmux and provider terms. | Keep reader-facing terms in task guides. |
| C4 | Runnable examples | 2 | 1 | A fresh public clone ran the catalog. The published MT Stack example still uses the retired agent_command_center selection ID. | Publish and verify the corrected example before applying it. |
| C5 | Accessible references | 2 | 1 | 41 of 45 destinations returned HTTP 200. Two private legacy setup URLs returned 404. Cursor auth and npm webpages returned 403; the pxpipe-proxy registry metadata returned 200. | Publish the corrected legacy references. |
| C6 | Positioning | 2 | 2 | The README describes project-aware launch and tracked tmux sessions, and identifies the separate CLI setup and optional notes owners. | — |
| D1 | Question-shaped FAQ | 3 | 3 | Five FAQ headings cover standalone installation, preview, provider CLIs, reopening sessions and desktop requirements. | — |
| D2 | llms.txt | 2 | N/A | Central owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 2 | The same project definition appears in the published README and the GitHub About field. | — |
| D4 | Disambiguation | 2 | 2 | The H1, About and topics identify a Linux tmux workspace for coding agents. Search surfaced multiple similarly named runners and terminal workspaces. | — |
| D5 | Machine-readable metadata | 1 | 1 | Published pyproject.toml sets the canonical GitHub URL, exact About description and six aligned workspace/provider keywords. | — |
| E1 | License | 3 | 3 | GitHub identifies MIT. LICENSE is linked from the README and the published pyproject.toml declares MIT. | — |
| E2 | Community files | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E3 | Templates | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E4 | Community Standards | 3 | N/A | GitHub community profile reports 42%. The owner's policy excludes community files. | — |
| F1 | Published site | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F2 | Titles and descriptions | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F3 | Share cards | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F4 | Crawlability | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F5 | Structured data | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| G1 | Published artifact | 3 | 0 | GitHub reports zero releases and tags. No separately published artifact from this repository was verified. | Decide whether to publish a release or package. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | There is no verified published package or release from this repository to compare with About. | Verify parity if an artifact is published. |
| G3 | Releases | 2 | 1 | Published CHANGELOG.md exists and GitHub reports zero releases or tags. | Tag a verified milestone only after owner authorization. |
| G4 | Install parity | 2 | 0 | The source installer catalog ran from a fresh clone. Independent release installation parity could not be measured. | Verify the artifact if one is published. |
| H1 | Own-network cross-links | 3 | 1.5 | The published ACC README links to MT Stack and the published hub links to the current ACC name. Broader related-repository coverage was not exhaustively audited. | Keep reciprocal setup links aligned. |
| H2 | Directories and lists | 3 | 0 | Searches for the exact canonical slug and independent directory listings did not establish a qualifying listing. | Review a relevant directory before drafting a submission. |
| H3 | Canonical write-up | 2 | 0 | No separate discoverability write-up with a canonical backlink was verified. The published incident notes do not serve this purpose. | Evaluate an onboarding guide for a distinct reader need. |
| H4 | Profile surfaces | 2 | 0 | GitHub shows four other profile pins. The profile README API returned 404. | Profile promotion needs the owner’s approval. |
| I1 | Activity | 2 | 2 | Published HEAD a5c68101 2026-12-29 Merge branch 'feat/linux_agent_command_center_antigravity-quota-autocontinue' matches origin/master. GitHub pushedAt=2026-12-29T16:38:24Z. See the graph below. | — |
| I2 | Release cadence | 1 | 0 | GitHub reports zero releases and the README makes no current stable-release claim. | Recheck after an approved release. |
| I3 | Triage | 1 | 1 | GitHub GraphQL shows zero open issues and pull requests. | — |
| I4 | Entry point | 1 | 0 | GitHub GraphQL shows zero pinned issues and zero discussions. | Publishing a pinned quickstart requires approval. |

### Recent default-branch commit graph (I1 evidence)

On 2026-12-29, GitHub’s commits API and the fetched `origin/master` agreed on `a5c68101c4fa1cadf23091b476d1efa7c60264ed`.
The published tree does not include a root `CITATION.cff`. The README links to MT Stack.

The previous publication instructions targeted an earlier branch state. Review any remaining changes against this published revision before choosing what to release.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   a5c68101 2026-12-29 Merge branch 'feat/linux_agent_command_center_antigravity-quota-autocontinue'
|\
| * f808b131 2026-12-29 feat(antigravity): add quota countdown timer and auto-continue
* |   d1171c1a 2026-12-29 Merge branch 'fix/linux_agent_command_center_portable'
|\ \
| |/
|/|
| * 7c4ec088 2026-12-29 fix: resolve the greeting harness project under the current home
| * ef70291a 2026-12-29 chore: document greeting session cleanup and redact summary diagnostics
|/
*   e835cb8f 2026-12-29 Merge branch 'docs/linux_agent_command_center_installer-performance'
|\
| * ef855f88 2026-12-29 docs(linux_agent_command_center): guide efficient installer updates
|/
*   62ceff01 2026-12-29 Merge branch 'perf/linux_agent_command_center_tracker-install'
|\
| * d8932ba1 2026-12-29 perf(install): avoid redundant setup and batch tracker builds
| * 9e55db7e 2026-12-29 chore(install): document setup status and trace test exits
|/
*   9b208c16 2026-12-29 Merge branch 'fix/linux_agent_command_center_antigravity-boot-continuation'
|\
| * 288d2ccc 2026-12-29 fix(antigravity): recover shutdown-interrupted Antigravity sessions on boot
```

### Verified local changes

All 29 public GitHub repository IDs and their metadata matched the owner registry. Authenticated GitHub served the README from `35a2560`. The current GitHub default `544370bf` differs only in the X11 help-overlay test, so the final candidate README is identical. ACC's About text and 11 topics remain in place. The MIT license API response, three badge files and zero tags and releases were checked again.

`uv lock --check` and `uv build` passed from local ACC release candidate `544370bf0ea11f6d3af4efd3613d3bba9dad77dd`. The source tarball SHA-256 is `7e48a54518f440577773b36950dd2601ec62c329ecdf3cd02d406deb6704c4b3`. It contains the bundled installer framework, README, change log, smoke test, MIT license and a disclaimer identical to the published Mt_stack disclaimer. The built wheel metadata names MIT and lists both legal files.

Ubuntu 24.04 with network disabled ran `bash tests/check_mt_stack_install.sh /stack /prompts` from the exact archive against published Mt_stack `7f77f94` and repaired local `a157ccb`. The tests verified installation, reconfiguration, focus-outline reuse, CLI help and session listing from a custom checkout parent, using fixture providers. The full Mt_stack installer suite passed. Linux CLI Setup passed 16 focused marketplace tests. Its broader suite passed 187 tests and reproduced one existing sibling-checkout contract failure on the unchanged baseline.

On Ubuntu 24.04.5 with GNOME on X11, the first native installer exposed two dependency gaps. The workstation started with Node.js 18 and Linux CLI Setup attempted marketplace registration for a fresh account before its Codex home existed. Mt_stack patch `5a1554a` installed Node.js 22.23.5 and npm 10.9.9 before Cline; Linux CLI Setup patch `a2a77bf` then installed all three selected Codex skills in a fresh account. Replaying archive `35a2560` with both fixes completed with exit 0. Only the X11 help-overlay test changed in `544370bf`; the runtime files are identical. Node.js was reused, the tracker service and monitor tmux session were active, and Codex, Claude Code, Cline, Grok, opencode, and Vibe answered their version commands. The indicator files and GNOME enabled setting were present. Loading the new extension into a fresh Shell process and authenticated provider requests were outside these checks. Public GitHub still serves Mt_stack `7f77f94` and Linux CLI Setup `e24e851`.

The final ACC Python 3.12 suite passed 3498 tests, with 8 skipped and 7 passing subtests. The help-overlay regression now waits for the required X11 window properties before exercising both shortcuts.

The earlier round scanned 247 GitHub branch heads with redacted Gitleaks output. Its seven generic matches were six LM Studio model identifier occurrences and one test-only correlation key. The final candidate directory scan found the same test-only correlation key and no other matches.

### Local README verification (2026-12-08)

Local `master` contains `ee91ca2` with canonical MT Stack references, a dynamic activity badge block, and the current ACC selector. The three badge images and the issue and activity destinations returned HTTP 200. GitHub's web commit-list endpoint returned HTTP 429; the default branch was verified through the GitHub API. The published score above remains tied to its measured revision.

### Verified GitHub homepage (2026-12-08)

GitHub About now links to the [installer preview](https://github.com/mikaeltorni/linux_agent_command_center#inspect-the-coding-agent-installer).
The field was previously empty. The rendered anchor resolved and a fresh public
clone returned 18 components using the preview command. GitHub returned the
same description, topics and branch after the update. Round 7 records the
pre-change baseline.

### Verified local discovery update (2026-12-08)

Local commit `46c7aee` adds a complete clone-and-preview example. A fresh public checkout returned 18 components. The existing unstaged README edit was preserved. The published score remains tied to GitHub's measured revision.

### Live topic verification

GitHub lists `codex-cli` among the repository's 12 topics. The published guide names Codex CLI as a supported session provider. The README evidence comes from `de33025f9eb36a0c125810f4a96ea1f3355a1f2d`. This metadata follow-up leaves the published score and round history intact.

### GitHub search verification

The GitHub repository search query `user:mikaeltorni linux_agent_command_center in:name is:public`
returned only the canonical repository. The owner-scoped query
`user:mikaeltorni topic:codex-cli is:public` returned it at position
5 of 6. This measures GitHub search within the
owner's public repositories.

### GitHub coding-agent topic follow-up

The [published README](https://github.com/mikaeltorni/linux_agent_command_center/blob/de33025f9eb36a0c125810f4a96ea1f3355a1f2d/README.md)
documents launching Cline and OpenCode through project-aware commands. GitHub readback confirmed the additional topics
`cline`, `opencode` and preservation of all existing topics.
The follow-up owner-scoped GitHub search returned the repository for both topics. The scored round retains its originally measured evidence.

### Agent Command Center discovery topic

The [published README](https://github.com/mikaeltorni/linux_agent_command_center/blob/de33025f9eb36a0c125810f4a96ea1f3355a1f2d/README.md)
identifies the project as the Agent Command Center coding-agent workspace. GitHub confirmed `agent-command-center` alongside the existing topics.
The scored round retains its originally measured evidence.

### Git worktree topic verification (2026-12-08)

The [published README](https://github.com/mikaeltorni/linux_agent_command_center/blob/de33025f9eb36a0c125810f4a96ea1f3355a1f2d/README.md) documents how Agent Command Center tracks linked worktree paths, unpushed and behind counts, and the time of the last file change. GitHub lists `git-worktree` alongside all 16 previous topics.

## Not applicable
| ID | Reason |
| --- | --- |
| D2 | Central owner policy excludes llms.txt. |
| E2 | Owner policy excludes public community and contribution files. |
| E3 | Owner policy excludes public community and contribution files. |
| E4 | Owner policy excludes public community and contribution files. |
| F1 | Central owner policy excludes independent documentation websites. |
| F2 | Central owner policy excludes independent documentation websites. |
| F3 | Central owner policy excludes independent documentation websites. |
| F4 | Central owner policy excludes independent documentation websites. |
| F5 | Central owner policy excludes independent documentation websites. |

## Penalties
| ID | Penalty | Points | Evidence |
| --- | --- | ---: | --- |
| P6 | Broken public references | 2 | The published README links to the now-private installation_scripts repository and DEPENDENCIES.md. Both returned HTTP 404. |

## Pending user actions
| Action | Why it needs the user | Exact command or draft |
| --- | --- | --- |
| Social preview and pinned entry point | GitHub has no custom social image or pinned quickstart. | Social preview caption: Agent Command Center, a Linux coding-agent workspace. Quickstart draft: Preview the installer components, choose standalone or Mt_stack installation, then run acc sessions list. |

| Release authorization | The repository is public. GitHub still serves zero tags and releases. | Review the 0.1.0 release candidate and CHANGELOG.md when selecting the first release. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-11-25 | 48.6/100 | Verified authenticated source, full branch graph, 18 components, selection JSON, local documentation, and nine GitHub topics. |
| 2 | 2026-11-25 | 48.6/100 | Reverified the current private default following its workflow-outline documentation update. Isolated component listing and JSON export passed. |
| 3 | 2026-12-05 | 39.9/100 | Reaudited the private GitHub default after installer, legal and workstation changes. Verified the authenticated metadata, commit graph, README, badge sources and release records. |
| 4 | 2026-12-05 | 66.2/100 | Verified private GitHub metadata and rendered README, source package and legal metadata, clean archive smoke and current GitHub release state. |
| 5 | 2026-12-05 | 66.2/100 | Checked the current private GitHub revision and verified the source archive on both mt_stack revisions after adding adjacent-checkout discovery. The remote release and public visibility are still pending. |
| 6 | 2026-12-05 | 66.2/100 | Rebuilt and verified the source candidate on Ubuntu GNOME with repaired dependencies. Updated install evidence for the authenticated private default. Publication-dependent criteria remain unchanged. |
| 7 | 2026-12-08 | 56.8/100 | Re-audited the public canonical name, exact published graph, project metadata, rendered links and a fresh unauthenticated installer catalog. |
