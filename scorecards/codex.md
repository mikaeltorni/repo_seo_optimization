# SEO Scorecard — codex

- Canonical URL: <https://github.com/mikaeltorni/codex>
- Round: 4   Date: 2026-11-25   Score: 35.2/100 (30.5/81 raw, 2 penalty)
- Verdict: in progress
- Public remote status: `main` at `0b03ab5d71409635eb1ea1f159857b5e38f3a51b`. GitHub identifies this as a fork of openai/codex.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | Codex CLI coding agent | Exact product phrase used in the README and the fork's About description. |
| Secondary | local coding agent; terminal coding agent; OpenAI Codex; AI coding CLI | Adjacent searches supported by the README's definition and install instructions. |
| Long-tail | install Codex CLI on Mac or Linux; install Codex CLI on Windows; run Codex with a ChatGPT plan; Codex command-line coding agent | Specific tasks answered by the quickstart. |
| Confusable with | Codex Web; Codex IDE integration; Codex desktop app | The README explicitly distinguishes these experiences. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 1.5 | GitHub now serves “Codex CLI Fork is a terminal coding agent based on OpenAI Codex, with native Goal shortcuts and a source installer for Codex and the Code Mode host.” The published README still opens with the upstream definition. | Publish the verified fork README. |
| A2 | Topics | 4 | 4 | GitHub returns 11 descriptive topics: cargo-build, cli, code-mode, codex-cli, codex-fork, coding-agent, developer-tools, openai-codex, rust, terminal, terminal-ui. | — |
| A3 | Homepage URL | 2 | 0 | GitHub serves an empty homepage field. | Reserve the homepage for an eligible canonical surface. |
| A4 | Name fit | 3 | 3 | The owner fork slug and executable are both codex. | — |
| A5 | Social preview | 3 | 0 | GitHub GraphQL reports no custom preview. The tree contains upstream splash artwork. | Prepare a fork-specific social preview. |
| B1 | H1 | 3 | 0 | The published opening uses HTML paragraphs and has no Markdown H1. | Add a semantic fork heading. |
| B2 | Value proposition | 3 | 1.5 | The opening describes upstream Codex CLI and obscures the fork’s scope. | Open with the exact fork definition. |
| B3 | Badges | 2 | 2 | Published README includes the three live Shields badges and working GitHub destinations. | — |
| B4 | Visual proof | 3 | 3 | The published opening displays upstream’s Codex CLI splash with alt text. | Retain the upstream splash. |
| B5 | Instant start | 2 | 1 | The published opening starts with upstream installation. The fork’s source component listing and fixture pass. | Place verified fork discovery alongside upstream routing. |
| B6 | Navigation | 2 | 0 | The 352-line README has no compact contents map. | Add links for fork, upstream and configuration. |
| C1 | Required sections | 3 | 1.5 | Quickstart, config and license sections exist; fork troubleshooting is scattered. | Add a fork-specific FAQ and route installation explicitly. |
| C2 | Heading semantics | 3 | 1.5 | Fork custom sections are visible, but the page lacks an H1. | Use a single H1 for the project identity. |
| C3 | Keyword coverage | 3 | 1.5 | Codex CLI and Code Mode occur naturally; the Markdown H1 is missing. | State fork functionality in the opening. |
| C4 | Runnable examples | 2 | 1 | Seventeen rendered command blocks; documented component listing and isolated lifecycle tests pass. | Keep native-build and fixture outcomes separate. |
| C5 | Accessible references | 2 | 1 | The rendered README has 24 distinct links; MT Stack returns 404 anonymously. | Replace the private hub link with the public CLI Setup guide. |
| C6 | Positioning | 2 | 2 | README distinguishes interactive CLI, IDE, desktop, and web and includes a source installer section. | — |
| D1 | Question-shaped FAQ | 3 | 0 | No fork FAQ section is rendered. | Answer common fork-specific questions. |
| D2 | llms.txt | 2 | N/A | Owner policy excludes this surface. | — |
| D3 | Definitional sentence | 2 | 0 | GitHub About and the first README sentence are different. | Use one concise scope definition in both. |
| D4 | Disambiguation | 2 | 1 | The README describes the major upstream product surfaces but starts with upstream rather than fork support. | Explicitly route upstream packages and this fork’s build. |
| D5 | Machine-readable metadata | 1 | 0 | codex-cli/package.json identifies the upstream package, which should retain upstream ownership. | Keep the upstream package and report the fork separately. |
| E1 | License | 3 | 3 | GitHub SPDX Apache-2.0, LICENSE, and README license text agree. | — |
| E2 | Community files | 2 | N/A | Owner policy excludes this surface. | — |
| E3 | Templates | 2 | N/A | Owner policy excludes this surface. | — |
| E4 | Community Standards | 3 | N/A | Owner policy excludes this surface. | — |
| F1 | Published site | 2 | N/A | Owner policy excludes this surface. | — |
| F2 | Titles and descriptions | 2 | N/A | Owner policy excludes this surface. | — |
| F3 | Share cards | 2 | N/A | Owner policy excludes this surface. | — |
| F4 | Crawlability | 2 | N/A | Owner policy excludes this surface. | — |
| F5 | Structured data | 2 | N/A | Owner policy excludes this surface. | — |
| G1 | Published artifact | 3 | 0 | GitHub returns zero releases for this fork; README’s package channels are upstream. | Preserve upstream distribution ownership. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | The package metadata targets upstream Codex and no fork package was verified. | Define releases only with the owner. |
| G3 | Releases | 2 | 0 | No fork-specific GitHub releases; the repository exposes inherited tags. | — |
| G4 | Install parity | 2 | 0 | The official packages install upstream. Fork source discovery is tested, without a fork release asset. | — |
| H1 | Own-network cross-links | 3 | 0 | The README links to private MT Stack, which is inaccessible anonymously. No usable reciprocal scoped link was verified. | Use the public CLI Setup guide and verify its backlink. |
| H2 | Directories and lists | 3 | 0 | No owned fork directory listing was verified. | Draft only if a relevant directory accepts personal forks. |
| H3 | Canonical write-up | 2 | 0 | No external fork write-up was measured. | Keep the fork overview in README. |
| H4 | Profile surfaces | 2 | 0 | No owner pin or profile README entry for the fork was verified. | Owner can choose a profile placement. |
| I1 | Activity | 2 | 2 | HEAD 0b03ab5d71 (2026-11-14, Merge obsolete review branch documentation cleanup) matches origin/main; pushedAt=2026-11-19T13:53:16Z. See graph below. | — |
| I2 | Release cadence | 1 | 0 | No fork release in the GitHub release API. | — |
| I3 | Triage | 1 | 0 | Issues are disabled, and the open PR query returned no records. | — |
| I4 | Entry point | 1 | 0 | Issues and Discussions are disabled, and pinned issue count is zero. | Use README opening until an owner selects another entry point. |

### Recent default-branch commit graph (I1 evidence)

GitHub API and fetched `origin/main` resolve to `0b03ab5d71409635eb1ea1f159857b5e38f3a51b`.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/main
```

```text
*   0b03ab5d71 2026-11-14 Merge obsolete review branch documentation cleanup
|\
| * d655486f49 2026-11-14 docs: remove obsolete review branch instructions
* | 199d3aafa5 2026-11-14 Merge regression coverage cleanup
|\|
| * e607afd24c 2026-11-14 docs: remove obsolete local build path
|/
*   72ba84c8e4 2026-11-13 merge: document native startup goals
|\
| * b9a9ab3602 2026-11-13 docs: explain native startup goals
* | 93bfd00567 2026-11-13 merge: preserve startup goal images
|\|
| * aa166b3892 2026-11-13 fix: preserve startup goal images
* | 4a5befa628 2026-11-13 merge: activate native goals on launch
|\|
| * 87ada2853b 2026-11-13 fix: activate native goals on launch
|/
*   6a62d44588 2026-11-07 Merge repeatable upstream release documentation
|\
| * 94b7cc990d 2026-11-07 docs(codex): document repeatable upstream release merges
|/
```

### Verified local README update

Commit `754e644cca` is merged in local `main` at `1d36659df4`. Verified render includes a fork H1, component discovery, a public CLI Setup link, five fork questions, and a clearly named upstream quickstart. The standalone installer test passed in isolated fixtures. The GitHub default-branch score uses the still-published README.

## Not applicable
| ID | Reason |
| --- | --- |
| D2 | Owner policy excludes llms.txt. |
| E2 | Central owner policy excludes the community files and checklist. |
| E3 | Central owner policy excludes the community files and checklist. |
| E4 | Central owner policy excludes the community files and checklist. |
| F1 | Central owner policy excludes an independent docs site. |
| F2 | Central owner policy excludes an independent docs site. |
| F3 | Central owner policy excludes an independent docs site. |
| F4 | Central owner policy excludes an independent docs site. |
| F5 | Central owner policy excludes an independent docs site. |

## Penalties
| ID | Penalty | Points | Evidence |
| --- | --- | ---: | --- |
| P6 | Broken link | 2 | Anonymous GET of https://github.com/mikaeltorni/mt_stack returned HTTP 404. |

## Pending user actions
| Action | Reason | Exact command or draft |
| --- | --- | --- |
| Fork packaging | The verified release flow is source-based and upstream bundles are managed independently. | Decide whether to maintain a signed, fork-specific install package. |

| Publish the verified documentation commit | GitHub still serves `0b03ab5d7`. This candidate contains only the checked README and required documentation assets. | `git -C /home/mk/.local/state/mt-stack-public-seo.kwXNHpGZ/public-docs-candidates.2qqqImg5/codex/checkout push https://github.com/mikaeltorni/codex.git b87b9262cc1eef8c1ae978c471d3737b71805294:refs/heads/main` |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-09-23 | 42.0/100 | Fresh GitHub inventory baseline for the newly public fork; README, metadata, license, release state, and issue availability were measured without changing the fork. |
| 2 | 2026-09-24 | 48.1/100 | Updated About and topics to distinguish the personal fork from OpenAI's upstream; preserved the 21 local default-branch commits and one unpublished feature-branch commit. |
| 3 | 2026-11-25 | 32.7/100 | Measured the fork’s current GitHub metadata and README. Verified the source installer discovery and isolated lifecycle fixtures. |
| 4 | 2026-11-25 | 35.2/100 | Verified a live fork-specific About description and 11 descriptive topics. Verified local README improvement at `754e644cca`. |
