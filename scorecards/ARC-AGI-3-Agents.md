# SEO Scorecard — ARC-AGI-3-Agents

- Canonical URL: <https://github.com/mikaeltorni/ARC-AGI-3-Agents>
- Round: 5   Date: 2026-09-24   Score: 61.7/100 (50/81 raw, 0 penalty)
- Verdict: README positioning and GitHub metadata remain aligned; the repository stays private and current GitHub activity is within the 90-day window.
- Remote status: GitHub identifies this as private. Local `main` and `origin/main` both point to `e1ba63c0`; GitHub reports `pushedAt` 2026-09-19T08:17:35Z and recognizes MIT.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | ARC-AGI-3 agent templates | Narrow query matching the repository's user-facing purpose. |
| Secondary | ARC-AGI-3 interactive reasoning; Python agents; agent swarm; game environment benchmark; AgentOps tracing | Adjacent searches supported by the current project surface. |
| Long-tail | build an ARC-AGI-3 agent in Python; random ARC-AGI-3 starter agent; ARC game action templates; LangGraph ARC-AGI agents; smolagents ARC-AGI template; record interactive benchmark sessions | Specific problem phrasings the documentation can answer truthfully. |
| Confusable with | arcprize/ARC-AGI-3-Agents upstream; ARC-AGI-1/2 datasets; ARC puzzle solvers | Names and adjacent projects that require clear positioning. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | gh repo view mikaeltorni/ARC-AGI-3-Agents --json description → exact definitional About sentence is present | — |
| A2 | Topics | 4 | 4 | gh repo view mikaeltorni/ARC-AGI-3-Agents --json repositoryTopics → 10 descriptive topics, including agent-templates, langgraph, smolagents, and arc-agi-3-agents | — |
| A3 | Homepage URL | 2 | 0 | gh repo view mikaeltorni/ARC-AGI-3-Agents --json homepageUrl → empty | User-owned: set a truthful project homepage or published docs URL. |
| A4 | Name fit | 3 | 3 | README.md:1 and repository name → descriptor-bearing H1 aligns the project name with its primary purpose | — |
| A5 | Social preview | 3 | 0 | gh repo view mikaeltorni/ARC-AGI-3-Agents --json usesCustomOpenGraphImage → false | User-owned: upload and select a custom social-preview image in GitHub settings. |
| B1 | H1 | 3 | 3 | README.md:1 → descriptor-bearing H1 contains the primary project phrase | — |
| B2 | Value proposition | 3 | 3 | README.md opening paragraph → exact definition states what the project is and who it serves | — |
| B3 | Badges | 2 | 2 | README.md:3-6 → Last commit, commit activity, and issue-count Shields badges | — |
| B4 | Visual proof | 3 | 0 | README.md:1-40 → no in-use screenshot or diagram above the fold | User-owned/content-dependent: add a real project screenshot or diagram only where it improves comprehension. |
| B5 | Instant start | 2 | 2 | README.md:19-57 → locked uv install plus random-agent run command gives an immediate benchmark entry point | — |
| B6 | Navigation | 2 | 2 | README.md → a contents map covers the long guide | — |
| C1 | Required sections | 3 | 3 | README.md headings → Features, Installation, Usage/Examples, Configuration, FAQ/Troubleshooting, Contributing, and License are all represented | — |
| C2 | Heading semantics | 3 | 3 | README.md headings → one H1, logical H2 sections, and nested H3 details without rendered level skips | — |
| C3 | Keyword coverage | 3 | 3 | README.md H1/first paragraph plus multiple H2 headings → primary phrase is used naturally in useful sections | — |
| C4 | Runnable examples | 2 | 2 | README.md fenced command blocks → language-tagged, copy-pasteable quickstart commands checked against the local tree | — |
| C5 | Accessible references | 2 | 2 | README.md link/image audit → relative files and heading targets resolve; labels and image alt text are descriptive | — |
| C6 | Positioning | 2 | 2 | README.md FAQ, scope, and limitations → project purpose and non-goals are explicit | — |
| D1 | Question-shaped FAQ | 3 | 3 | README.md → five or more question-shaped FAQ headings with explanatory answers | — |
| D2 | llms.txt | 2 | N/A | owner policy: no `llms.txt` in any repository — the machine-readable definition is carried by the README and the About text | — |
| D3 | Definitional sentence | 2 | 2 | README.md and About → the same exact Name-is-category-for-audience sentence is repeated | — |
| D4 | Disambiguation | 2 | 2 | README.md/About/topics → project-specific positioning separates the name from adjacent or upstream projects | — |
| D5 | Machine-readable metadata | 1 | 1 | pyproject.toml and uv.lock → project description, keywords, MIT license, and locked dependencies are aligned | — |
| E1 | License | 3 | 3 | LICENSE and gh community profile → MIT License recognized remotely | — |
| E2 | Community files | 2 | N/A | Local `git ls-files` after the policy merge → no `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, or `SECURITY.md`; excluded by owner policy | — |
| E3 | Templates | 2 | N/A | Local `git ls-files .github` after the policy merge → no issue or pull-request templates; excluded by owner policy | — |
| E4 | Community Standards | 3 | N/A | Owner policy excludes community-process files from every public repository; remote checklist is not used as a target | — |
| F1 | Published site | 2 | N/A | owner policy: no static docs site — the repository is read on GitHub itself and GitHub Pages stays disabled | — |
| F2 | Titles and descriptions | 2 | N/A | owner policy: no site pages, so no titles or meta descriptions | — |
| F3 | Share cards | 2 | N/A | owner policy: no site pages, so no Open Graph or Twitter cards | — |
| F4 | Crawlability | 2 | N/A | owner policy: no `robots.txt` or `sitemap.xml`, because there is no published site to crawl | — |
| F5 | Structured data | 2 | N/A | owner policy: no site pages to carry JSON-LD structured data | — |
| G1 | Published artifact | 3 | 0 | No GitHub release or independently published artifact was found for this repository | No further local action is warranted until the relevant external surface is available. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No registry metadata was found that mirrors this repository | Publish only if this project has a user-owned, stable ecosystem artifact. |
| G3 | Releases | 2 | 0 | gh release list → no published release | No further local action is warranted until the relevant external surface is available. |
| G4 | Install parity | 2 | 0 | No registry install command is available to execute for this repository | No further local action is warranted until the relevant external surface is available. |
| H1 | Own-network cross-links | 3 | 0 | Owner-network README scan → no reciprocal descriptive link pair was found | Add only relevant reciprocal project links as the owner network grows. |
| H2 | Directories and lists | 3 | 0 | No public directory placement is recorded for this private repository | Keep the repository private; no public listing is appropriate. |
| H3 | Canonical write-up | 2 | 0 | No separate public write-up or pinned discussion is recorded for this private repository | Keep project details within the private repository. |
| H4 | Profile surfaces | 2 | 0 | No public profile link is recorded for this private repository | Keep the private repository off public profile surfaces. |
| I1 | Activity | 2 | 2 | gh repo view mikaeltorni/ARC-AGI-3-Agents --json pushedAt → 2026-09-19T08:17:35Z; within the 90-day activity window | — |
| I2 | Release cadence | 1 | 0 | gh release list → no release and no explicit stable-and-complete statement | Create a release only when the project has a stable distributable milestone. |
| I3 | Triage | 1 | 0 | gh issue list --state open → no open queue; no response-age evidence is available | Use the issue template and record response/closure evidence after public triage. |
| I4 | Entry point | 1 | 0 | No pinned issue/discussion pointing to the quickstart was recorded | User-owned: pin an issue/discussion that routes visitors to the verified quickstart. |
## Not applicable
| ID | Reason |
| --- | --- |
| D2 | llms.txt out of scope by owner policy |
| E2 | community and contribution files are out of scope by owner policy |
| E3 | community and contribution files are out of scope by owner policy |
| E4 | community and contribution files are out of scope by owner policy |
| F1 | static docs site out of scope by owner policy |
| F2 | static docs site out of scope by owner policy |
| F3 | static docs site out of scope by owner policy |
| F4 | static docs site out of scope by owner policy |
| F5 | static docs site out of scope by owner policy |

## Penalties
| ID | Penalty | Points | Evidence |
| --- | --- | ---: | --- |
| — | Broken links or missing images in the README or docs site | 0 | Local relative-file and heading-target audit found no broken README references; no docs site exists by owner policy. |

## Pending user actions
| Action | Why it needs the user | Exact command / draft |
| --- | --- | --- |
| Configure a truthful homepage and custom social preview where desired | GitHub settings and any public docs hosting are external user-owned surfaces. | Set homepage URL and upload/select a project-specific social preview in repository settings. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-08-27 | 19/100 | Baseline audit recorded before this round's documentation and metadata changes. |
| 2 | 2026-08-27 | 57/100 | README navigation, community trust files, CI checks, machine-readable discovery metadata, and local license/documentation corrections were merged; remaining public-surface work is user-owned. |
| 3 | 2026-08-28 | 62.5/100 | Removed the static docs site and llms.txt per owner policy; scored the site rows (D2, F1-F5) N/A and recorded the policy in the repository's AGENTS.md |
| 4 | 2026-09-19 | 59.3/100 | Applied the owner-wide community-file exclusion locally; E2-E4 are now N/A, and the local default-branch removal remains pending user-authorized push. |
| 5 | 2026-09-24 | 61.7/100 | Fresh private-visibility, metadata, and branch-sync checks confirmed the owner-policy cleanup is published; updated activity evidence after the September 19 push and kept public directory/profile actions out of scope for this private repository. |
