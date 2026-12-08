# SEO Scorecard — linux_agent_command_center

- Canonical URL: <https://github.com/mikaeltorni/linux_agent_command_center>
- Round: 6   Date: 2026-12-05   Score: 66.2/100 (49/74 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `544370bf0ea11f6d3af4efd3613d3bba9dad77dd`. GitHub repository ID `R_kgDOSlSPLA`. Visibility private.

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
| A1 | About description | 3 | 3 | Authenticated GitHub About and rendered README opening share the same 137-character Linux coding-agent workspace definition. | — |
| A2 | Topics | 4 | 4 | GitHub shows 11 topics including linux, coding-agent-workspace, python, tmux, codex, claude-code, session-management and terminal-workspace. | — |
| A3 | Homepage URL | 2 | 0 | The GitHub homepage field is empty; there is no release or eligible registry landing page. | Use the first release as the entry point when available. |
| A4 | Name fit | 3 | 1.5 | The repository slug matches project naming and the primary command agent-command-center, though the name by itself does not identify tmux or coding agents. | Keep the Linux coding-agent descriptor at the opening. |
| A5 | Social preview | 3 | 0 | GitHub usesCustomOpenGraphImage=false. | A GitHub Settings social image is needed to earn this criterion. |
| B1 | H1 | 3 | 3 | Rendered README has one H1, Agent Command Center — Linux coding-agent workspace. | — |
| B2 | Value proposition | 3 | 3 | The standalone definition appears immediately after the stack attribution, before badges and the feature list. | — |
| B3 | Badges | 2 | 2 | All three linked badge sources are served from private HEAD. The December 5 snapshot shows last commit 2026-12-05, 1011 commits in 30 days at 67af4b1 and zero open issues at measurement. | Refresh the dated snapshot in a future maintenance round. |
| B4 | Visual proof | 3 | 3 | GitHub HTML contains the above-the-fold Mermaid session lifecycle with a title and description. It shows launch, tracking and reopening in three steps. | — |
| B5 | Instant start | 2 | 1 | The opening links to installation and shows the verified component discovery command. The workstation section documents the default setup verified on real Ubuntu GNOME. | Full credit requires the complete install and first-result example near the opening. |
| B6 | Navigation | 2 | 2 | The 3314-line README begins with working links to installation, usage, configuration, FAQ and the legal files. | — |
| C1 | Required sections | 3 | 3 | GitHub headings now include the Linux coding-agent workspace feature overview, installation prerequisites, Usage, Configuration, Troubleshooting, Contributing and linked license. | — |
| C2 | Heading semantics | 3 | 3 | GitHub HTML contains 46 headings including one H1. Source parsing found no skipped levels. | — |
| C3 | Keyword coverage | 3 | 1.5 | The exact primary phrase is in the H1, first product paragraph and one H2. Natural terms cover tmux sessions, Codex CLI, provider setup, session listing and tracking. | Use the primary term where it clarifies a section. |
| C4 | Runnable examples | 2 | 1 | Verified standalone discovery, selected stack install and reconfiguration, and the default native workstation install from the source distribution. | The README still includes path examples that need local values, and the native test covers version probes without provider credentials. |
| C5 | Accessible references | 2 | 1 | 46 distinct rendered hrefs and three accessible badge sources. Relative files and navigation targets exist. Two external links returned 403; private GitHub destinations require authenticated access. | Recheck unauthenticated external access when publishing. |
| C6 | Positioning | 2 | 2 | README explains who should use ACC and separates tracked sessions, native CLI provisioning and optional Notes integration by owner. | — |
| D1 | Question-shaped FAQ | 3 | 3 | Five rendered questions answer whether ACC needs Phrase Automation, how to preview setup, who installs provider CLIs, how to reopen sessions and which desktop features are supported. | — |
| D2 | llms.txt | 2 | N/A | Central owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 2 | Exact current GitHub About sentence matches the rendered README and package summary. | — |
| D4 | Disambiguation | 2 | 2 | The README and About identify Linux, coding agents and tmux explicitly. The current platform and workspace topics reinforce that meaning. | — |
| D5 | Machine-readable metadata | 1 | 1 | Source package metadata sets the About summary, project URL and six aligned keywords. Parsed the built wheel METADATA to verify the identical summary and keywords. | — |
| E1 | License | 3 | 3 | GitHub license API returns MIT. The README links LICENSE and the stack DISCLAIMER.md. The built distribution declares License-Expression: MIT and includes both files. | — |
| E2 | Community files | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E3 | Templates | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E4 | Community Standards | 3 | N/A | Owner policy excludes public community and contribution files. | — |
| F1 | Published site | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F2 | Titles and descriptions | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F3 | Share cards | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F4 | Crawlability | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F5 | Structured data | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| G1 | Published artifact | 3 | 0 | Authenticated GitHub lists zero releases and no published artifact. uv build produced local source and wheel distributions only. | Use the local source candidate for owner review before publishing. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No published registry or release metadata to compare. The built source candidate metadata agrees with GitHub About. | Check the release page once the source candidate is authorized. |
| G3 | Releases | 2 | 1 | CHANGELOG.md contains the initial unreleased notes. GitHub serves zero tags and releases. | Set a release version and tag after the owner approves. |
| G4 | Install parity | 2 | 0 | The local 0.1.0 source archive passed both Ubuntu 24.04 fixture runs and a native GNOME workstation installation with the repaired local dependencies. GitHub has no published release artifact. | Verify the published archive with the released dependencies once available. |
| H1 | Own-network cross-links | 3 | 0 | Authenticated private ACC links to public mt_stack. Published mt_stack 7f77f94 mentions ACC and shows the workstation command, but ACC is private and automatic dependency staging is in the local hub. | Verify admission and reciprocal links after visibility approval and after the hub changes are released. |
| H2 | Directories and lists | 3 | N/A | Public promotion would disclose a private repository. | — |
| H3 | Canonical write-up | 2 | N/A | Public promotion would disclose a private repository. | — |
| H4 | Profile surfaces | 2 | N/A | Public promotion would disclose a private repository. | — |
| I1 | Activity | 2 | 2 | HEAD 544370b (2026-12-05, Merge branch chore/agent_command_center_release-readiness) matches origin/master. GitHub pushedAt=2026-12-05T16:45:13Z. See graph below. | — |
| I2 | Release cadence | 1 | 0 | Zero GitHub release records. | Date the first release when authorized. |
| I3 | Triage | 1 | 1 | Authenticated GraphQL reports zero open issues and pull requests; Issues enabled. | — |
| I4 | Entry point | 1 | 0 | Authenticated GraphQL reports zero pinned issues and Discussions disabled. | Pin a quickstart when public publishing is authorized. |

### Recent default-branch commit graph (I1 evidence)

Matched the authenticated GitHub API commit and fetched origin/master.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   544370b 2026-12-05 Merge branch 'chore/agent_command_center_release-readiness'
|\
| * 5d390a0 2026-12-05 test: await X11 help overlay window state
|/
*   35a2560 2026-12-05 Merge branch 'chore/agent_command_center_release-readiness'
|\
| * b2fee46 2026-12-05 docs: document native ACC workstation prerequisites
* | 29cbe6c 2026-12-05 Merge branch 'chore/agent_command_center_release-readiness'
|\|
| * 7ee14ce 2026-12-05 test: model Node 22 in Mt_stack release smoke
|/
*   0fcdde4 2026-12-05 Merge branch 'fix/agent_command_center_afk-monitor-standby'
|\
| * bbfb027 2026-12-05 docs: describe AFK monitor standby
* | f2a3707 2026-12-05 Merge branch 'fix/agent_command_center_afk-monitor-standby'
|\|
| * 87f8c4f 2026-12-05 fix(afk): put monitors in standby after the idle timeout
|/
*   5b7f69f 2026-12-05 Merge branch 'chore/agent_command_center_release-readiness'
|\
| * 6a0ed61 2026-12-05 docs: explain ACC checkout discovery with Mt_stack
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
| H2 | Public promotion would disclose a private repository. |
| H3 | Public promotion would disclose a private repository. |
| H4 | Public promotion would disclose a private repository. |

## Penalties
| ID | Penalty | Points | Evidence |
| --- | --- | ---: | --- |
| None | None | 0 | No confirmed penalty instance in the measured checkout. |

## Pending user actions
| Action | Why it needs the user | Exact command or draft |
| --- | --- | --- |
| Publish the verified local README | Local commit `ee91ca2` awaits publication authorization. Review outgoing commits before pushing. | `git -C /home/mk/projects/linux_agent_command_center push origin master` |
| Release authorization | ACC is private and GitHub serves zero tags or releases. Selecting a source snapshot and changing visibility are owner decisions. | Suggested first release title: Agent Command Center 0.1.0. Use the tested 0.1.0 candidate and CHANGELOG.md when authorizing the release. |
| Public hub publication | The local hub contains checkout staging and Node.js routing. Linux CLI Setup has the fresh Codex home fix locally. | Publish both dependency fixes with the ACC release to reproduce the native path from current default branches. |
| Social preview and pinned entry point | GitHub has no custom social image or pinned quickstart. | Social preview caption: Agent Command Center, a Linux coding-agent workspace. Quickstart draft: Preview the installer components, choose standalone or Mt_stack installation, then run acc sessions list. |
| Public reach | The published artifact, reciprocal links, and public indexing need a public ACC release. | Verify the public release URL, publish the reciprocal link, and measure discoverability after anonymous access works. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-11-25 | 48.6/100 | Verified authenticated source, full branch graph, 18 components, selection JSON, local documentation, and nine GitHub topics. |
| 2 | 2026-11-25 | 48.6/100 | Reverified the current private default following its workflow-outline documentation update. Isolated component listing and JSON export passed. |
| 3 | 2026-12-05 | 39.9/100 | Reaudited the private GitHub default after installer, legal and workstation changes. Verified the authenticated metadata, commit graph, README, badge sources and release records. |
| 4 | 2026-12-05 | 66.2/100 | Verified private GitHub metadata and rendered README, source package and legal metadata, clean archive smoke and current GitHub release state. |
| 5 | 2026-12-05 | 66.2/100 | Checked the current private GitHub revision and verified the source archive on both mt_stack revisions after adding adjacent-checkout discovery. The remote release and public visibility are still pending. |
| 6 | 2026-12-05 | 66.2/100 | Rebuilt and verified the source candidate on Ubuntu GNOME with repaired dependencies. Updated install evidence for the authenticated private default. Publication-dependent criteria remain unchanged. |
