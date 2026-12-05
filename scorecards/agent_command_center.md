# SEO Scorecard — agent_command_center

- Canonical URL: <https://github.com/mikaeltorni/agent_command_center>
- Round: 3   Date: 2026-12-05   Score: 39.9/100 (29.5/74 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `67af4b1d99308dcb1d4fa75589643abf78d24d00`. GitHub repository ID `R_kgDOSlSPLA`. Visibility private.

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
| A1 | About description | 3 | 1.5 | Fetched About states launch, track and resume across projects and providers; the exact primary phrase is absent. | Align About and README on the same definition. |
| A2 | Topics | 4 | 2 | GitHub lists nine descriptive topics including Python, tmux, coding-agents and session-management. | Add Linux and coding-agent-workspace to cover the platform and primary phrase. |
| A3 | Homepage URL | 2 | 0 | The GitHub homepage field is empty; there is no release or eligible registry landing page. | Use the first release as the entry point when available. |
| A4 | Name fit | 3 | 1.5 | The repository slug matches project naming and the primary command agent-command-center, though the name by itself does not identify tmux or coding agents. | Keep the Linux coding-agent descriptor at the opening. |
| A5 | Social preview | 3 | 0 | GitHub usesCustomOpenGraphImage=false. | A GitHub Settings social image is needed to earn this criterion. |
| B1 | H1 | 3 | 3 | Rendered README has one H1, Agent Command Center — Linux coding-agent workspace. | — |
| B2 | Value proposition | 3 | 1.5 | The concrete definition is in the opening, after the stack dependency note and badges. | Place the definition immediately after stack attribution. |
| B3 | Badges | 2 | 1 | Three authenticated badge sources and their destinations exist; the static snapshot still says 2026-11-25. | Refresh the date and counts from the verified default ref. |
| B4 | Visual proof | 3 | 0 | Only three activity badges are embedded near the opening. | Show the launch, track and resume flow above the fold. |
| B5 | Instant start | 2 | 1 | Opening documents verified installer component discovery, with installation farther down. The local Ubuntu smoke test exercises a fixture dependency install. | Make the verified setup and resulting session command easy to find. |
| B6 | Navigation | 2 | 2 | Five navigation links point to tracked section headings in the 3244-line README. | — |
| C1 | Required sections | 3 | 1.5 | Substantive installation, usage, configuration, troubleshooting, contributing and license are present. Feature overview is spread across the opening and usage. | Add a short feature overview. |
| C2 | Heading semantics | 3 | 1.5 | Rendered 39 headings, one H1, 19 H2s and one H4 without an H3 parent. | Fix skipped levels without breaking existing anchors. |
| C3 | Keyword coverage | 3 | 1.5 | Primary phrase occurs in H1. Installation and usage cover tmux, Codex CLI, provider setup, session listing and tracking. | Use the primary phrase naturally in the opening and relevant sections. |
| C4 | Runnable examples | 2 | 1 | 39 fenced blocks, one untagged project tree. Verified CLI discovery and selected installer paths; operational examples have their own prerequisites. | Label the project tree and keep verified commands prominent. |
| C5 | Accessible references | 2 | 1 | 46 distinct rendered hrefs and three images. All relative files exist. 18 external requests returned 200; two returned 403. Five GitHub web requests returned 404 anonymously for repositories verified through authenticated API. | Resolve public access at release and recheck the two external front doors. |
| C6 | Positioning | 2 | 2 | README explains who should use ACC and separates tracked sessions, native CLI provisioning and optional Notes integration by owner. | — |
| D1 | Question-shaped FAQ | 3 | 0 | No question headings in the current GitHub README. | Answer common installation and session questions. |
| D2 | llms.txt | 2 | N/A | Central owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 2 | The exact authenticated About definition is in README. | Keep the two definitions in agreement. |
| D4 | Disambiguation | 2 | 1 | README names Linux coding-agent workspace; the About and broad project slug could identify the tmux workflows more clearly. | Align keyword, description and platform topics. |
| D5 | Machine-readable metadata | 1 | 0 | pyproject.toml focuses on LM Studio, Codex, Qwen and TTS, and declares no discovery keywords. | Align source project metadata. |
| E1 | License | 3 | 1.5 | Authenticated license endpoint reports MIT. HEAD contains LICENSE and DISCLAIMER.md and README links both. pyproject.toml has no license field. | Declare the same license in source project metadata. |
| E2 | Community files | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E3 | Templates | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E4 | Community Standards | 3 | N/A | Owner policy excludes public community and contribution files. | — |
| F1 | Published site | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F2 | Titles and descriptions | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F3 | Share cards | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F4 | Crawlability | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F5 | Structured data | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| G1 | Published artifact | 3 | 0 | Authenticated GitHub release list returned zero release records and assets. The documented installer runs from a checkout. | Verify a prepared source archive before any authorized release. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No registry upload or release asset is referenced in the package manifest or official instructions. | Use matched metadata if the owner elects to distribute an artifact. |
| G3 | Releases | 2 | 0 | Authenticated release and tag queries both returned zero records; there is no CHANGELOG.md at GitHub HEAD. | Prepare release notes locally. |
| G4 | Install parity | 2 | 0 | No GitHub release artifact exists. The local installer smoke does not establish parity for a future public artifact. | Verify the candidate archive and rerun after publication. |
| H1 | Own-network cross-links | 3 | 0 | The public mt_stack README mentions ACC and shows an explicit opt-in invocation; an accessible reciprocal project link is absent. | When ACC is public, verify the reciprocal link and public registry admission. |
| H2 | Directories and lists | 3 | N/A | Public promotion would disclose a private repository. | — |
| H3 | Canonical write-up | 2 | N/A | Public promotion would disclose a private repository. | — |
| H4 | Profile surfaces | 2 | N/A | Public promotion would disclose a private repository. | — |
| I1 | Activity | 2 | 2 | HEAD 67af4b1 (2026-12-05, Merge branch fix/agent_command_center_keyboard-workflows-shortcuts) matches fetched origin/master. GitHub pushedAt=2026-12-05T13:36:29Z. See graph below. | — |
| I2 | Release cadence | 1 | 0 | Zero GitHub release records. | Date the first release when authorized. |
| I3 | Triage | 1 | 1 | Authenticated GraphQL reports zero open issues and pull requests; Issues enabled. | — |
| I4 | Entry point | 1 | 0 | Authenticated GraphQL reports zero pinned issues and Discussions disabled. | Pin a quickstart when public publishing is authorized. |

### Recent default-branch commit graph (I1 evidence)

Matched the authenticated GitHub API commit and fetched origin/master.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   67af4b1 2026-12-05 Merge branch 'fix/agent_command_center_keyboard-workflows-shortcuts'
|\
| * 5f32391 2026-12-05 fix: resolve cpa through Linux Keyboard Workflows
* |   d9c8b9b 2026-12-05 Merge branch 'chore/agent_command_center_release-readiness'
|\ \
| |/
|/|
| * 72534a7 2026-12-05 test: isolate AFK launcher interpreter selection
* | 1e17767 2026-12-05 Merge branch 'chore/agent_command_center_release-readiness'
|\|
| * 763016d 2026-12-05 docs: document ACC release setup and workstation verification
| *   9c7943f 2026-12-05 Merge current ACC master into release preparation
| |\
| |/
|/|
* |   5a7f3df 2026-12-05 Merge branch 'feat/agent_command_center_afk-status-hotkey' (hotkey launch fix)
|\ \
| * | eeb1103 2026-12-05 fix: make the acc-afk-status hotkey actually open the window
* | |   eb9f440 2026-12-05 Merge branch 'chore/agent_command_center_release-readiness'
|\ \ \
| | |/
| |/|
| * | 87fe8fd 2026-12-05 docs: add the stack release disclaimer
* | | b1e1906 2026-12-05 Merge branch 'chore/agent_command_center_release-readiness'
|\| |
```

### Verified local changes

The owner inventory contained 29 public repositories. All immutable IDs and current metadata matched the registry. ACC remains separately eligible for authenticated private review. Local release tests cover Ubuntu Python 3.12, real mt_stack and ACC installer routing with native/provider fixtures, and the standalone menu.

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
| Private SEO maintenance | Public promotion would disclose this private project. | Continue authenticated review of README and installer metadata. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-11-25 | 48.6/100 | Verified authenticated source, full branch graph, 18 components, selection JSON, local documentation, and nine GitHub topics. |
| 2 | 2026-11-25 | 48.6/100 | Reverified the current private default following its workflow-outline documentation update. Isolated component listing and JSON export passed. |
| 3 | 2026-12-05 | 39.9/100 | Reaudited the private GitHub default after installer, legal and workstation changes. Verified the authenticated metadata, commit graph, README, badge sources and release records. |
