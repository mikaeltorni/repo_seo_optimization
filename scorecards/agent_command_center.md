# SEO Scorecard — agent_command_center

- Canonical URL: <https://github.com/mikaeltorni/agent_command_center>
- Round: 5   Date: 2026-12-05   Score: 66.2/100 (49/74 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `5b7f69fce189cf39404dc3657a38186142e304d8`. GitHub repository ID `R_kgDOSlSPLA`. Visibility private.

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
| B5 | Instant start | 2 | 1 | README links installation and shows the verified component discovery form. Both hub revisions pass selected setup with prepared checkouts. Full default desktop and native-provider installation remains unmeasured. | Rerun the standalone and workstation default install on a fresh supported desktop for release parity. |
| B6 | Navigation | 2 | 2 | The 3295-line README begins with working links to installation, usage, configuration, FAQ and the legal files. | — |
| C1 | Required sections | 3 | 3 | GitHub headings now include the Linux coding-agent workspace feature overview, installation prerequisites, Usage, Configuration, Troubleshooting, Contributing and linked license. | — |
| C2 | Heading semantics | 3 | 3 | GitHub HTML contains 46 headings including one H1. Source parsing found no skipped levels. | — |
| C3 | Keyword coverage | 3 | 1.5 | The exact primary phrase is in the H1, first product paragraph and one H2. Natural terms cover tmux sessions, Codex CLI, provider setup, session listing and tracking. | Use the primary term where it clarifies a section. |
| C4 | Runnable examples | 2 | 1 | All 40 fenced blocks have language tags. Verified standalone discovery, the selected stack install and reconfigure, and resulting CLI help and session listing through the built source archive. | Verify the full desktop/provider setup paths before claiming all examples were run. |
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
| G4 | Install parity | 2 | 0 | The 0.1.0 source archive passed Ubuntu 24.04 integration using both published and local mt_stack installers and fixture native providers. No released artifact exists to test. | Verify a published archive on a fresh Ubuntu GNOME desktop with native providers. |
| H1 | Own-network cross-links | 3 | 0 | Authenticated private ACC links to public mt_stack. Published mt_stack 7f77f94 mentions ACC and shows the workstation command, but ACC is private and automatic dependency staging is in the local hub. | Verify admission and reciprocal links after visibility approval and after the hub changes are released. |
| H2 | Directories and lists | 3 | N/A | Public promotion would disclose a private repository. | — |
| H3 | Canonical write-up | 2 | N/A | Public promotion would disclose a private repository. | — |
| H4 | Profile surfaces | 2 | N/A | Public promotion would disclose a private repository. | — |
| I1 | Activity | 2 | 2 | HEAD 5b7f69f (2026-12-05, Merge branch chore/agent_command_center_release-readiness) matches fetched origin/master. GitHub pushedAt=2026-12-05T13:46:05Z. See graph below. | — |
| I2 | Release cadence | 1 | 0 | Zero GitHub release records. | Date the first release when authorized. |
| I3 | Triage | 1 | 1 | Authenticated GraphQL reports zero open issues and pull requests; Issues enabled. | — |
| I4 | Entry point | 1 | 0 | Authenticated GraphQL reports zero pinned issues and Discussions disabled. | Pin a quickstart when public publishing is authorized. |

### Recent default-branch commit graph (I1 evidence)

Matched the authenticated GitHub API commit and fetched origin/master.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   5b7f69f 2026-12-05 Merge branch 'chore/agent_command_center_release-readiness'
|\
| * 6a0ed61 2026-12-05 docs: explain ACC checkout discovery with Mt_stack
* | 78de4a8 2026-12-05 Merge branch 'chore/agent_command_center_release-readiness'
|\|
| * c3e9613 2026-12-05 fix: discover ACC dependencies beside its checkout
* | e0080b1 2026-12-05 Merge branch 'chore/agent_command_center_release-readiness'
|\|
| * d64b99a 2026-12-05 docs: prepare ACC for release discovery
| *   7d39289 2026-12-05 Sync current ACC master before release discovery updates
| |\
* | \   e0949e3 2026-12-05 Merge branch 'fix/agent_command_center_keyboard-workflows-shortcuts'
|\ \ \
| |_|/
|/| |
| * | 5545b02 2026-12-05 docs: document Linux Keyboard Workflows shortcut discovery
* | | 67af4b1 2026-12-05 Merge branch 'fix/agent_command_center_keyboard-workflows-shortcuts'
|\| |
| * | 5f32391 2026-12-05 fix: resolve cpa through Linux Keyboard Workflows
* | |   d9c8b9b 2026-12-05 Merge branch 'chore/agent_command_center_release-readiness'
|\ \ \
| |/ /
|/| /
| |/
```

### Verified local changes

The owner inventory contained 29 public repositories. All immutable IDs and current metadata matched the registry. GitHub private About and topics were updated from their round 3 baseline while ACC retained private visibility. Authenticated GitHub served the updated README and three stored badge images.

`uv lock --check` and `uv build` passed. The local `agent_command_center-0.1.0.tar.gz` was built from exact default commit `5b7f69fc`, with SHA-256 `5a686703c7edd49f543804993f9bddb17c0ffede0637df9e40da1fee5b6a5945`. It contains the bundled framework, installer, README, change log, license, disclaimer and smoke test. The candidate scan returned the same test-only correlation key.

Ubuntu 24.04 with network disabled passed `bash tests/check_mt_stack_install.sh /stack /prompts` from the exact archive against published `7f77f94` and local `6b746e8`. The real hub and ACC ran with fixture native-provider and focus-indicator actions. Both runs verified dry run, selected install, reconfiguration, installed help and session listing with staged owner checkouts under a custom parent. The earlier published-hub test exited 1 when ACC looked for the outline owner under the fixture home. The candidate reuses prepared adjacent checkouts. The local hub also passed its separate fresh-fetch and dependency routing suite.

The final Ubuntu 24.04 Python 3.12 suite passed 3493 tests, with 8 skipped and 7 passing subtests. The installer update passed 109 focused tests. Isolated packaged discovery returned 18 components with valid selection JSON and no runtime deployment. The installed tracker service is active. The redacted Gitleaks review of all 247 GitHub branch heads at the start of this work found seven generic matches, six LM Studio model identifier occurrences and one test-only correlation key.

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
| Release authorization | ACC is private and GitHub serves zero tags or releases. Selecting a source snapshot and changing visibility are owner decisions. | Suggested first release title: Agent Command Center 0.1.0. Use the Unreleased section in CHANGELOG.md as the release notes after the checkout and desktop verification. |
| Public hub publication | The local public hub contains automatic checkout staging and prerequisite ordering. The published hub works with pre-staged checkouts. | Keep the documented manual staging steps until the owner releases the local workstation update. |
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
