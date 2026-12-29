# SEO Scorecard — codex

- Canonical URL: <https://github.com/mikaeltorni/codex>
- Round: 6   Date: 2026-12-08   Score: 58/100 (47/81 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `main` at `9aef70578cba9343e728ae5e86b30038e220c9a2` on 2026-12-29. Public repository ID `R_kgDOUma1Iw`.
- The score and penalties reflect the dated round above. The 2026-12-29 publication check updates B3 and I1 evidence only.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | Codex CLI fork | Build and use a Codex fork with Goal shortcuts and the native Code Mode host. |
| Secondary | OpenAI Codex, terminal coding agent, Rust, native Goal shortcuts, Code Mode | Established concepts supported by the documented interface. |
| Long-tail | build a Codex fork from source, install the Code Mode host, use native Goal shortcuts, see the fork installer selection, use official npm instructions separately | Concrete setup queries answered by the docs. |
| Confusable with | OpenAI upstream Codex and packaged CLI installation | Distinguish the project using the command and scope from the README. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | Current GitHub About and published README use the same definition: Codex CLI Fork is a terminal coding agent based on OpenAI Codex, with native Goal shortcuts and a source installer for Codex and the Code Mode host. | — |
| A2 | Topics | 4 | 4 | GitHub lists 13 relevant topics: cargo-build, cli, code-mode, codex-cli, codex-fork, coding-agent, developer-tools, goal-mode, linux, openai-codex, rust, terminal, terminal-ui. | — |
| A3 | Homepage URL | 2 | 1 | The GitHub About homepage points to the verified published README section [quickstart](https://github.com/mikaeltorni/codex#standalone-fork-installer-and-selection-menu). | A standalone canonical distribution would meet the broader criterion. |
| A4 | Name fit | 3 | 3 | GitHub slug and physical directory are both `codex`. The README title identifies the project and its audience. | — |
| A5 | Social preview | 3 | 0 | GitHub has no custom preview and the published fork tree has no dedicated social card. | Prepare a fork-specific preview. |
| B1 | H1 | 3 | 3 | The rendered README opens with one H1, Codex CLI Fork — Goal shortcuts and Code Mode. | — |
| B2 | Value proposition | 3 | 3 | The opening describes fork-specific Goal shortcuts and how to build both executables. | — |
| B3 | Badges | 2 | 1 | Scored round — All three activity badge images resolved with yesterday, 23/month and zero issues. The graph and issue pages returned 200. The branch commits web page returned 429 and the branch API returned 200. Update on 2026-12-29 — At `9aef70578c`, the README opening has Last commit, Commit activity and Issues. All three images and their three GitHub destinations returned HTTP 200. | — |
| B4 | Visual proof | 3 | 1.5 | The opening splash returned 200 and has alt text. It depicts upstream Codex. | Use an image of the fork’s Goal or Code Mode interface. |
| B5 | Instant start | 2 | 1 | The published one-command preview listed `codex_cli` in a fresh anonymous clone. The snippet assumes a checkout. | Include the clone and directory commands. |
| B6 | Navigation | 2 | 2 | The 400-line guide has 4 verified navigation anchors. | — |
| C1 | Required sections | 3 | 1.5 | The README covers upstream and fork installation, configuration through linked docs, Goal controls, troubleshooting, FAQ and lifecycle. License is in the repository. | Keep fork-specific usage and prerequisites easy to find. |
| C2 | Heading semantics | 3 | 3 | The rendered guide has one H1 and nested H2 and H3 sections. | — |
| C3 | Keyword coverage | 3 | 1.5 | The title, opening and FAQ use Codex CLI fork and the Goal and Code Mode terms. | — |
| C4 | Runnable examples | 2 | 1 | The README has 18 language-tagged fences. The published component query passed from fresh state. | Check commands that need an installed environment separately. |
| C5 | Accessible references | 2 | 1 | 24 of 25 external or file destinations returned HTTP 200 and all 4 internal navigation anchors were verified. The branch commits web page returned 429 while the branch API returned the exact head. | Recheck the web destination with a fresh quota. |
| C6 | Positioning | 2 | 2 | The guide identifies which features belong to this fork and labels upstream installation separately. | — |
| D1 | Question-shaped FAQ | 3 | 3 | The published README contains 5 question headings in the FAQ. | — |
| D2 | llms.txt | 2 | N/A | Central owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 2 | The same project definition appears in the published README and current About description. | — |
| D4 | Disambiguation | 2 | 2 | GitHub identifies the OpenAI fork relationship and the README names the fork-specific features. | — |
| D5 | Machine-readable metadata | 1 | 0 | The published tree has upstream package metadata. No canonical fork-specific citation or package was verified. | Assess fork-specific citation metadata. |
| E1 | License | 3 | 3 | GitHub recognizes Apache-2.0 and publishes the root LICENSE. | — |
| E2 | Community files | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E3 | Templates | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E4 | Community Standards | 3 | N/A | Owner policy excludes public community and contribution files. | — |
| F1 | Published site | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F2 | Titles and descriptions | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F3 | Share cards | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F4 | Crawlability | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F5 | Structured data | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| G1 | Published artifact | 3 | 0 | GitHub reports zero releases and no separately published project artifact was verified. | Evaluate a supported artifact. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No independently published registry metadata was verified for comparison. | Verify parity if an artifact is published. |
| G3 | Releases | 2 | 0 | GitHub reports zero releases and 1381 tags. The changelog points to OpenAI’s upstream releases. | Record notes with a supported release. |
| G4 | Install parity | 2 | 0 | The published source preview was verified. No separate distribution artifact was available for installation parity. | Verify parity for an approved artifact. |
| H1 | Own-network cross-links | 3 | 1.5 | The published hub and CLI Setup guides reciprocate links to the fork. | — |
| H2 | Directories and lists | 3 | 0 | Current searches found no independently verified fork-specific listing. | Check listing fit before drafting a submission. |
| H3 | Canonical write-up | 2 | 1 | The MT Stack guide explains the project’s role and links to the canonical repository. | Evaluate a dedicated write-up if needed. |
| H4 | Profile surfaces | 2 | 0 | The project is absent from the four public profile pins and the profile README endpoint returned 404. | Profile placement requires owner approval. |
| I1 | Activity | 2 | 2 | Published HEAD 9aef70578c 2026-12-10 chore: ignore root tmp directory matches origin/main. GitHub pushedAt=2026-12-09T22:59:13Z. See the graph below. | — |
| I2 | Release cadence | 1 | 0 | GitHub lists zero releases and no current project release milestone was verified. | Review cadence on a supported release. |
| I3 | Triage | 1 | 0 | GitHub shows zero open issue and pull request records. Issues are disabled. | — |
| I4 | Entry point | 1 | 0 | GitHub shows zero pinned issues and zero discussions. Discussions are disabled. | A pinned entry requires approval. |

### Recent default-branch commit graph (I1 evidence)

On 2026-12-29, GitHub’s commits API and the fetched `origin/main` agreed on `9aef70578cba9343e728ae5e86b30038e220c9a2`.
The published tree does not include a root `CITATION.cff`. The README links to MT Stack.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/main
```

```text
* 9aef70578c 2026-12-10 chore: ignore root tmp directory
*   6001b138fb 2026-12-08 Merge branch 'feat/codex_gar-sync'
|\
| * 29e7ccb569 2026-12-08 fix(installer-support): sync declare -gar allowlist fix from linux_installation_scripts_functions@b62e2a0
|/
*   81f338677a 2026-12-08 Merge branch 'docs/codex_source-preview'
|\
| * caf96ef4e9 2026-12-08 docs: make the fork preview self-contained
|/
*   2d6d1fbb74 2026-12-08 Merge branch 'feat/codex_helpers-allowlist'
|\
| * 9a745db969 2026-12-07 fix(installer): sync vendored installer_helpers.sh repo-URL allowlist from framework f5576109
* |   dba8582b7c 2026-12-08 Merge commit 'b87b9262cc1eef8c1ae978c471d3737b71805294' into chore/codex_stack-publish
|\ \
| |/
|/|
| * b87b9262cc 2026-11-25 docs: improve public installation discovery
* |   4d178cfd5d 2026-12-07 Merge branch 'feat/codex_loader-pin'
|\ \
| * | c949889fca 2026-12-07 fix(installer-support): resolve loader pin to framework commit SHA
| * | 4db0a2f7cf 2026-12-07 fix(codex): pin vendored framework ref and sha256-verify downloaded support files
```

### Verified local changes

GitHub default at `b87b9262c` matches the verified published README and branch graph. Link audit passed all 28 distinct destinations, including activity badges.

### GitHub feature topics

The [published README](https://github.com/mikaeltorni/codex/blob/dba8582b7ce4e6884f776dbcf5e7a72eca93c4e6/README.md)
documents the fork's configurable wait and automatic resume after usage limits reset. GitHub readback confirmed `rate-limits` alongside
the existing topics. The scored round retains its originally measured evidence.

### Component selection topic verification (2026-12-08)

The [published fork README](https://github.com/mikaeltorni/codex/blob/dba8582b7ce4e6884f776dbcf5e7a72eca93c4e6/README.md) documents how to list and select the `codex_cli` native build component. GitHub lists `component-selection` alongside all 15 previous topics. GitHub search also returns this project for the `topic:component-selection` filter when forks are included.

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
| None | None | 0 | Of 25 external or file destinations, 24 returned HTTP 200. GitHub rate-limited the branch history web page. The corresponding API returned the exact branch head. No confirmed broken link. |

## Pending user actions
| Action | Why it needs the user | Exact command or draft |
| --- | --- | --- |
| Review packaging and promotion | New releases, profile changes, and third-party submissions require a separate publication decision. | Select a supported release or listing and verify its distribution before submission. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-09-23 | 42.0/100 | Fresh GitHub inventory baseline for the newly public fork; README, metadata, license, release state, and issue availability were measured without changing the fork. |
| 2 | 2026-09-24 | 48.1/100 | Updated About and topics to distinguish the personal fork from OpenAI's upstream; preserved the 21 local default-branch commits and one unpublished feature-branch commit. |
| 3 | 2026-11-25 | 32.7/100 | Measured the fork’s current GitHub metadata and README. Verified the source installer discovery and isolated lifecycle fixtures. |
| 4 | 2026-11-25 | 35.2/100 | Verified a live fork-specific About description and 11 descriptive topics. Verified local README improvement at `754e644cca`. |
| 5 | 2026-11-25 | 59.9/100 | Verified published README, activity badges, FAQ, relationships and GitHub metadata against the exact delivered revision. |
| 6 | 2026-12-08 | 58/100 | Re-audited the published branch, quickstart, graph, links and health. Set and verified the GitHub About quickstart link and two relevant topics. |
