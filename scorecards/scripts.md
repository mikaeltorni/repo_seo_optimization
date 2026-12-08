# SEO Scorecard — scripts

- Canonical URL: <https://github.com/mikaeltorni/scripts>
- Round: 5   Date: 2026-12-08   Score: 60.2/100 (53/88 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `4bcbdb33d24f7c65474077ea7d8e83bd79737713`. Authenticated GitHub metadata confirms private visibility.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | Python automation scripts | Narrow query matching the repository's user-facing purpose. |
| Secondary | ffmpeg video trimmer; Gemini file analyzer; log filtering; GitHub private fork automation; AutoHotkey Windows tasks | Adjacent searches supported by the current project surface. |
| Long-tail | lossless ffmpeg video trimming script; Gemini folder file analyzer; Python log filter for LLMs; GitHub private fork helper; Windows startup task automation; ignored-file tree scanner | Specific problem phrasings the documentation can answer truthfully. |
| Confusable with | generic shell-script collections; unrelated automation frameworks; the Python scripts language | Names and adjacent projects that require clear positioning. |

## Criteria

| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | Current private GitHub About definition matches the authenticated README opening. | — |
| A2 | Topics | 4 | 4 | GitHub reports 11 relevant topics, including Python automation, log analysis and video processing. | — |
| A3 | Homepage URL | 2 | 1 | The authenticated GitHub About homepage points to the verified README quickstart. | — |
| A4 | Name fit | 3 | 2 | The physical directory and GitHub name are scripts. The README identifies the standalone Python and AutoHotkey collection. | — |
| A5 | Social preview | 3 | 0 | GitHub reports no custom social image and the root README has no preview asset. | — |
| B1 | H1 | 3 | 3 | One H1 names scripts and Python Automation Scripts. | — |
| B2 | Value proposition | 3 | 3 | The opening definition identifies a standalone automation collection and its developer audience. | — |
| B3 | Badges | 2 | 0 | The published README has three activity badges. All three Shields images return repo not found for the private repository. | Authenticated branch activity is recorded under I1. |
| B4 | Visual proof | 3 | 0 | The authenticated README opening has no screenshot or workflow diagram. | — |
| B5 | Instant start | 2 | 1 | The documented log filter help ran at the exact published head from a fresh authenticated SSH clone. The published quickstart shows HTTPS. | Document the tested authenticated route. |
| B6 | Navigation | 2 | 2 | The short guide includes a linked tool table near the opening. | — |
| C1 | Required sections | 3 | 3 | Features, tool prerequisites, usage, configuration, FAQ, contribution guidance and license are present. | — |
| C2 | Heading semantics | 3 | 1.5 | One H1 and nested FAQ headings. Several H2 headings are generic. | — |
| C3 | Keyword coverage | 3 | 3 | Python automation scripts appears in the title, opening and usage headings. The tool table supplies adjacent vocabulary. | — |
| C4 | Runnable examples | 2 | 1 | The log filter help passed from the private checkout. The generic tool example contains placeholders. | Use individual tool READMEs for exact commands. |
| C5 | Accessible references | 2 | 1 | All README relative links resolved in the authenticated clone and the related public repository returned 200. Private branch and issue access is verified through GitHub APIs. Anonymous badge data is unavailable. | — |
| C6 | Positioning | 2 | 2 | The README describes standalone tools and explains that each has its own dependencies. | — |
| D1 | Question-shaped FAQ | 3 | 3 | Five question headings cover selecting a tool, video encoding, credentials, platforms and installation. | — |
| D2 | llms.txt | 2 | N/A | owner policy: no `llms.txt` in any repository — the machine-readable definition is carried by the README and the About text | — |
| D3 | Definitional sentence | 2 | 2 | The root README and authenticated GitHub About use the same definition. | — |
| D4 | Disambiguation | 2 | 2 | The title and description distinguish Python and AutoHotkey scripts by their automation scope. | — |
| D5 | Machine-readable metadata | 1 | 1 | The authenticated citation matches the About description and MIT license. | — |
| E1 | License | 3 | 3 | GitHub reports MIT and the README links the root license file. | — |
| E2 | Community files | 2 | 2 | Authenticated tree contains the project contribution guide, conduct policy and security policy. | — |
| E3 | Templates | 2 | 2 | Authenticated tree contains the existing issue and pull request templates. | — |
| E4 | Community Standards | 3 | 3 | Authenticated GitHub community profile reports 100%. | — |
| F1 | Published site | 2 | N/A | owner policy: no static docs site — the repository is read on GitHub itself and GitHub Pages stays disabled | — |
| F2 | Titles and descriptions | 2 | N/A | owner policy: no site pages, so no titles or meta descriptions | — |
| F3 | Share cards | 2 | N/A | owner policy: no site pages, so no Open Graph or Twitter cards | — |
| F4 | Crawlability | 2 | N/A | owner policy: no `robots.txt` or `sitemap.xml`, because there is no published site to crawl | — |
| F5 | Structured data | 2 | N/A | owner policy: no site pages to carry JSON-LD structured data | — |
| G1 | Published artifact | 3 | 0 | GitHub reports zero releases. The README describes separately run source tools; no distribution artifact was verified. | — |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No separately published collection metadata was verified. | — |
| G3 | Releases | 2 | 0 | GitHub reports zero releases and zero tags. | — |
| G4 | Install parity | 2 | 0 | The source help check passed. No distributed artifact was available for install parity. | — |
| H1 | Own-network cross-links | 3 | 1.5 | The private README links to Coding Tools. Its published README links to Programming Prompts. | Preserve the visibility boundary for private project references. |
| H2 | Directories and lists | 3 | 0 | This authenticated audit established no directory placements. | — |
| H3 | Canonical write-up | 2 | 0 | No separate authorized write-up evidence. GitHub reports zero discussions. | — |
| H4 | Profile surfaces | 2 | 0 | No authorized public profile placement for this private repository was established. | — |
| I1 | Activity | 2 | 2 | Authenticated HEAD 4bcbdb3 2026-11-14 Merge scripts documentation cleanup matches origin/master. GitHub pushedAt=2026-11-18T18:06:44Z. See graph below. | — |
| I2 | Release cadence | 1 | 0 | GitHub reports zero releases and the README has no stable-and-complete release declaration. | — |
| I3 | Triage | 1 | 1 | GitHub reports zero open issues or pull requests, with issues enabled. | — |
| I4 | Entry point | 1 | 0 | GitHub reports zero pinned issues and zero discussions. | — |

### Recent default-branch commit graph (I1 evidence)

The authenticated GitHub API head matches the fetched remote-tracking ref.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   4bcbdb3 2026-11-14 Merge scripts documentation cleanup
|\
| * b2cd2dd 2026-11-14 docs: correct video cutter invocation
|/
*   f4bbfec 2026-09-25 Merge author surname correction
|\
| * 3ab43be 2026-09-25 docs(citation): correct author surname
|/
*   85034d7 2026-08-28 Merge chore/no-ci: remove the SEO-round CI workflow
|\
| * 9000b59 2026-08-28 chore(no-ci): remove the SEO-round CI workflow
|/
*   1c3c73a 2026-08-27 Merge docs/seo-round-2026-08-27: move SEO scorecard to seo_optimization
|\
| * cb02772 2026-08-27 docs(seo): move scorecard to seo_optimization
* | afcfda5 2026-08-27 Merge docs/seo-round-2026-08-27: record Round 2 scorecard
|\|
| * 80fefaa 2026-08-27 docs(seo-round-2026-08-27): record Round 2 scorecard
* | b1facd5 2026-08-27 Merge docs/seo-round-2026-08-27: simplify validation workflow
|\|
| * 484bad1 2026-08-27 ci(seo-round-2026-08-27): simplify validation workflow
```

## Not applicable
| ID | Reason |
| --- | --- |
| D2 | llms.txt out of scope by owner policy |
| F1 | static docs site out of scope by owner policy |
| F2 | static docs site out of scope by owner policy |
| F3 | static docs site out of scope by owner policy |
| F4 | static docs site out of scope by owner policy |
| F5 | static docs site out of scope by owner policy |

## Penalties

| ID | Penalty | Points | Evidence |
| --- | --- | ---: | --- |
| None | None | 0 | Authenticated repository references resolved. B3 accounts for private badge data. |

## Pending user actions

| Action | Why it needs the user | Exact command / draft |
| --- | --- | --- |
| Publish reviewed private README cleanup | Source publication requires explicit approval. | Reverify the private default branch and inspect outgoing commits before publication. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-08-27 | 22/100 | Baseline audit recorded before this round's documentation and metadata changes. |
| 2 | 2026-08-27 | 59/100 | README navigation, community trust files, CI checks, machine-readable discovery metadata, and local license/documentation corrections were merged; remaining public-surface work is user-owned. |
| 3 | 2026-08-28 | 64.8/100 | Removed the static docs site and llms.txt per owner policy; scored the site rows (D2, F1-F5) N/A and recorded the policy in the repository's AGENTS.md |
| 4 | 2026-09-24 | 64.8/100 | Fresh README, GitHub metadata, branch-sync, and private community-profile checks confirmed the existing content and published project files remain accurate; no justified README change was identified. |
| 5 | 2026-12-08 | 60.2/100 | Re-audited the private default branch, verified the About quickstart and authenticated clone, and recorded unavailable Shields data. |
