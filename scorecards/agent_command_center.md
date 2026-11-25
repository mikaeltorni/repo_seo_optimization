# SEO Scorecard — agent_command_center

- Canonical URL: <https://github.com/mikaeltorni/agent_command_center>
- Round: 2   Date: 2026-11-25   Score: 48.6/100 (36/74 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `cbf86e7428a6b4d273524cbb8b0e11a04d0112ce`. GitHub repository ID `R_kgDOSlSPLA`; visibility private.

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
| A1 | About description | 3 | 3 | GitHub About: Agent Command Center is a Linux terminal workspace for launching, tracking, and resuming coding-agent sessions across projects and providers. | — |
| A2 | Topics | 4 | 4 | GitHub returned 9 topics: ai-agents, automation, claude-code, codex, python, tmux, coding-agents, session-management, terminal-workspace. | — |
| A3 | Homepage URL | 2 | 0 | GitHub homepage field: empty. | Use a canonical start URL when there is an eligible published release or registry page. |
| A4 | Name fit | 3 | 1.5 | `agent_command_center` describes Linux coding-agent workspace. | Keep the descriptive repository name and README entrypoint. |
| A5 | Social preview | 3 | 0 | GitHub usesCustomOpenGraphImage=False; repository preview file present=False. | Set a reviewed 1280×640 image in GitHub Settings. |
| B1 | H1 | 3 | 3 | Rendered H1s (1): Agent Command Center — Linux coding-agent workspace. | — |
| B2 | Value proposition | 3 | 3 | README opening is present. | — |
| B3 | Badges | 2 | 1 | Published README has all three activity badge kinds. | Use the verified Last commit, Commit activity, and Issues block. |
| B4 | Visual proof | 3 | 0 | No observed above-the-fold project visual. | Use a real screenshot or documented use-case diagram. |
| B5 | Instant start | 2 | 1 | The README lists the verified component query from an isolated home. Exported selection parses as JSON. A full installation was not required for this audit. | Add a short verified setup example near the top. |
| B6 | Navigation | 2 | 2 | README has 2811 lines and 4 rendered section links. | — |
| C1 | Required sections | 3 | 1.5 | Rendered sections include Inspect the coding-agent installer, Repository dependencies, Technology Stack, Project Structure, Installation, Usage. | Keep features, installation, usage, settings, troubleshooting, contributing and licensing findable. |
| C2 | Heading semantics | 3 | 1.5 | Rendered headings: 35 including 1 H1 and 18 H2. | Fix unclear headings and preserve existing anchors. |
| C3 | Keyword coverage | 3 | 1.5 | Measured keyword is 'Linux coding-agent workspace'. Rendered H1: Agent Command Center — Linux coding-agent workspace. | Use the phrase naturally in the project introduction and relevant guides. |
| C4 | Runnable examples | 2 | 1 | 38 rendered fenced blocks, 3 untagged. Verification remains limited to listed project checks. | Keep candidate commands runnable and document their prerequisites. |
| C5 | Accessible references | 2 | 1 | 34 rendered links. Confirmed inaccessible to the intended reader: none. Inconclusive: https://cursor.com/dashboard/usage, https://www.npmjs.com/package/pxpipe-proxy. | Repair dead destinations and keep descriptive links and visual alt text. |
| C6 | Positioning | 2 | 2 | README distinguishes session and wrapper ownership from the native CLI installer and documents existing downstream integration. | — |
| D1 | Question-shaped FAQ | 3 | 0 | 0 question headings rendered in the README. | Document recurring support questions in plain language. |
| D2 | llms.txt | 2 | N/A | Central owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 2 | Exact About definition occurs in the rendered README. | — |
| D4 | Disambiguation | 2 | 1 | GitHub slug and metadata identify Linux coding-agent workspace. | Keep positioning specific to the supported platform and behavior. |
| D5 | Machine-readable metadata | 1 | 0 | No confirmed published package or citation metadata aligned to About. | Align project metadata where the package or manifest supports it. |
| E1 | License | 3 | 3 | GitHub SPDX MIT. Tracked root legal files: LICENSE. | — |
| E2 | Community files | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E3 | Templates | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E4 | Community Standards | 3 | N/A | Owner policy excludes public community and contribution files. | — |
| F1 | Published site | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F2 | Titles and descriptions | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F3 | Share cards | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F4 | Crawlability | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F5 | Structured data | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| G1 | Published artifact | 3 | 0 | GitHub released artifacts: 0. No separate eligible fork/product artifact was verified. | Assess a source release only with a supported distribution and owner approval. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No separately verified artifact metadata to compare with GitHub About. | Check description and support links if an artifact is adopted. |
| G3 | Releases | 2 | 0 | GitHub output: 0 release records and 0 tag records in the measured page. | Prepare release notes for a supported milestone. |
| G4 | Install parity | 2 | 0 | No independent published artifact was available for a parity run. | Verify a release end to end once approved. |
| H1 | Own-network cross-links | 3 | 0 | No public reciprocal owner-project link was independently verified. | Link genuinely related public owners where the guides complement each other. |
| H2 | Directories and lists | 3 | N/A | Public promotion would disclose a private repository. | — |
| H3 | Canonical write-up | 2 | N/A | Public promotion would disclose a private repository. | — |
| H4 | Profile surfaces | 2 | N/A | Public promotion would disclose a private repository. | — |
| I1 | Activity | 2 | 2 | HEAD cbf86e7 (2026-11-25, Merge branch 'fix/agent_command_center_repository-task-descriptions') matches origin/master; pushedAt=2026-11-25T09:18:34Z. See graph below. | — |
| I2 | Release cadence | 1 | 0 | GitHub shows 0 releases; no verified current stable milestone. | Evaluate cadence on an approved release. |
| I3 | Triage | 1 | 1 | Open issue/PR records: 0; Issues enabled=True. | — |
| I4 | Entry point | 1 | 0 | Pinned issues: 0; Discussions enabled=False. | A pinned quickstart requires an explicit external publication decision. |

### Recent default-branch commit graph (I1 evidence)

Matched the authenticated GitHub API commit and fetched origin/master.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   cbf86e7 2026-11-25 Merge branch 'fix/agent_command_center_repository-task-descriptions'
|\
| * 0e94f54 2026-11-25 docs(workflow): describe repository-scoped task labels
* | 7f1727a 2026-11-25 Merge branch 'fix/agent_command_center_repository-task-descriptions'
|\|
| * 647e745 2026-11-25 fix(workflow): show repository edit scopes
|/
*   fe95638 2026-11-25 Merge branch 'docs/agent_command_center_mt-stack-seo'
|\
| * 37f8521 2026-11-25 docs: clarify coding-agent workspace setup
|/
*   5eafef8 2026-11-25 Merge branch 'fix/agent_command_center_combined-rate-finish'
|\
| * 8bcd417 2026-11-25 docs: describe combined rate limit finish speech
* | 68de218 2026-11-25 Merge branch 'fix/agent_command_center_combined-rate-finish'
|\|
| * c452927 2026-11-25 fix: include final rate limit in all agents announcement
|/
*   52f5ea7 2026-11-24 Merge branch 'fix/agent_command_center_vibe-global-workflow'
|\
| * baf986d 2026-11-24 docs(vibe): document workflow startup and prompt reload
```

### Verified local changes

Verified the current private GitHub revision and exact README link set under authenticated access. Isolated catalog returns 18 components and the selection export is valid JSON.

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
