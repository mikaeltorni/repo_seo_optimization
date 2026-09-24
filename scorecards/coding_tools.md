# SEO Scorecard — coding_tools

- Canonical URL: <https://github.com/mikaeltorni/coding_tools>
- Round: 11   Date: 2026-09-24   Score: 66/100 (53.5/81 raw, 0 penalty)
- Verdict: in progress; the above-fold quickstart now installs declared requirements and safely confirms the real CLI options, while a live suggestion still requires starting the local model server and keyboard monitor.
- Public remote status: Local `master` and `origin/master` both point to `4192544d`; GitHub reports the repository license as MIT and `pushedAt` as 2026-09-24T13:47:37Z.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | local AI git commit message generator | Narrow query matching the repository's user-facing purpose. |
| Secondary | Gemma commit messages; llama.cpp code-diff analysis; conventional commits; offline developer tools; GGUF local LLM | Adjacent searches supported by the current project surface. |
| Long-tail | generate conventional commits from git diff locally; fine-tuned Gemma 3 commit assistant; llama.cpp commit message tool; offline git commit suggestions; multi-repository commit message generator; CUDA GGUF developer tool | Specific problem phrasings the documentation can answer truthfully. |
| Confusable with | GitHub's generated commit messages; cloud commit assistants; generic Git GUI commit editors | Names and adjacent projects that require clear positioning. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | gh repo view mikaeltorni/coding_tools --json description → exact definitional About sentence is present | — |
| A2 | Topics | 4 | 4 | gh repo view mikaeltorni/coding_tools --json repositoryTopics → 13 descriptive topics, including commit-assistant, git-tools, and offline-ai | — |
| A3 | Homepage URL | 2 | 0 | gh repo view mikaeltorni/coding_tools --json homepageUrl → empty | User-owned: set a truthful project homepage or published docs URL. |
| A4 | Name fit | 3 | 2 | README.md:1 and repository name → descriptor-bearing H1 aligns the project name with its primary purpose | Repository name is serviceable but generic; keep the descriptor-bearing README/About positioning. |
| A5 | Social preview | 3 | 0 | gh repo view mikaeltorni/coding_tools --json usesCustomOpenGraphImage → false | User-owned: upload and select a custom social-preview image in GitHub settings. |
| B1 | H1 | 3 | 3 | README.md:1 → descriptor-bearing H1 contains the primary project phrase | — |
| B2 | Value proposition | 3 | 3 | README.md opening paragraph → exact definition states what the project is and who it serves | — |
| B3 | Badges | 2 | 2 | README.md:3-6 → Last commit, commit activity, and issue-count Shields badges | — |
| B4 | Visual proof | 3 | 3 | README.md:9 and docs/commit-flow.svg → accessible 1280×640 commit-flow diagram appears immediately after the value proposition; SVG XML and local reference checks passed | — |
| B5 | Instant start | 2 | 1 | README.md:17-32 → quickstart installs `requirements.txt` and runs the verified `main.py --help`, which reports the actual positional repository paths and generation options without starting keyboard monitoring or contacting a model server | A generated suggestion requires the local server and keyboard monitor; this live path was not run because it registers global hotkeys, including a commit action. |
| B6 | Navigation | 2 | 2 | README.md → a contents map covers the long guide | — |
| C1 | Required sections | 3 | 3 | README.md headings → Features, Installation, Usage/Examples, Configuration, FAQ/Troubleshooting, Contributing, and License are all represented | — |
| C2 | Heading semantics | 3 | 3 | README.md headings → one H1, logical H2 sections, and nested H3 details without rendered level skips | — |
| C3 | Keyword coverage | 3 | 3 | README.md H1/first paragraph plus multiple H2 headings → primary phrase is used naturally in useful sections | — |
| C4 | Runnable examples | 2 | 1.5 | README.md fenced command blocks → language-tagged, copy-pasteable quickstart commands checked against the local tree | Some setup paths still require external services or model/server prerequisites. |
| C5 | Accessible references | 2 | 2 | README.md link/image audit → relative files and heading targets resolve; labels and image alt text are descriptive | — |
| C6 | Positioning | 2 | 2 | README.md FAQ, scope, and limitations → project purpose and non-goals are explicit | — |
| D1 | Question-shaped FAQ | 3 | 3 | README.md → five or more question-shaped FAQ headings with explanatory answers | — |
| D2 | llms.txt | 2 | N/A | owner policy: no `llms.txt` in any repository — the machine-readable definition is carried by the README and the About text | — |
| D3 | Definitional sentence | 2 | 2 | README.md and About → the same exact Name-is-category-for-audience sentence is repeated | — |
| D4 | Disambiguation | 2 | 2 | README.md/About/topics → project-specific positioning separates the name from adjacent or upstream projects | — |
| D5 | Machine-readable metadata | 1 | 1 | CITATION.cff:1-12 → CFF 1.2.0 with abstract, author, repository-code, and MIT license | — |
| E1 | License | 3 | 3 | `LICENSE` and README name MIT; `gh repo view mikaeltorni/coding_tools --json licenseInfo` → `MIT License`; third-party notices are separate | — |
| E2 | Community files | 2 | N/A | Local `git ls-files` after the policy merge → no root or nested `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, or `SECURITY.md`; excluded by owner policy | — |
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
| H1 | Own-network cross-links | 3 | 3 | README.md:49 → descriptive link to the public Programming Prompts commit-guidelines source; programming_prompts/README.md:42 → reciprocal coding_tools link | — |
| H2 | Directories and lists | 3 | 0 | No verified directory/list placement was recorded; submissions are external and user-owned | User-owned: submit to relevant directories/lists and record accepted URLs. |
| H3 | Canonical write-up | 2 | 0 | No owner-controlled canonical write-up or pinned discussion was recorded | User-owned: publish a canonical technical write-up or pinned discussion. |
| H4 | Profile surfaces | 2 | 0 | No profile README or pinned-project evidence was recorded | User-owned: add profile README/pinned-project evidence. |
| I1 | Activity | 2 | 2 | `gh repo view mikaeltorni/coding_tools --json pushedAt` → 2026-09-24T13:47:37Z; within the 90-day activity window | — |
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
| Publish directory/profile/write-up surfaces where appropriate | External submissions, profile edits, and publication require the owner's accounts and approval. | Record each accepted URL and status in this scorecard before counting it. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-08-27 | 17/100 | Baseline audit recorded before this round's documentation and metadata changes. |
| 2 | 2026-08-27 | 60.5/100 | README navigation, community trust files, CI checks, machine-readable discovery metadata, and local license/documentation corrections were merged; remaining public-surface work is user-owned. |
| 3 | 2026-08-28 | 60.5/100 | Fresh inventory and SEO baseline re-audit; existing workflows were preserved and no CI work was added. |
| 4 | 2026-08-28 | 61.5/100 | Added an accessible above-fold commit-flow diagram; recorded the pre-existing private-repository link penalty for focused cleanup. |
| 5 | 2026-08-28 | 63.5/100 | Replaced the inaccessible private-repository link with a verified public Programming Prompts commit-guidelines link; penalty cleared. |
| 6 | 2026-08-28 | 62/100 | Corrected own-network evidence after the private-link cleanup; the public replacement is one-way pending a reciprocal link. |
| 7 | 2026-08-28 | 72.5/100 | Added a static docs landing page with canonical metadata, Open Graph/Twitter tags, crawl files, machine-readable llms.txt, and SoftwareSourceCode + FAQPage JSON-LD; reciprocal Programming Prompts linking is now evidenced. |
| 8 | 2026-08-28 | 69.9/100 | Removed the static docs site and llms.txt per owner policy; scored the site rows (D2, F1-F5) N/A and recorded the policy in the repository's AGENTS.md |
| 9 | 2026-09-19 | 67.3/100 | Applied the owner-wide community-file exclusion locally; E2-E4 are now N/A, and the local default-branch removal remains pending user-authorized push. |
| 10 | 2026-09-24 | 66/100 | Fresh audit confirmed local and remote `master` are in sync and GitHub recognizes MIT; corrected B5 to partial because the above-fold quickstart stops at CLI help. |
| 11 | 2026-09-24 | 66/100 | Merged and pushed a verified dependency-install and safe CLI-help quickstart; retained partial B5 because generating a suggestion activates the local server and global keyboard hooks, which were not run. |
