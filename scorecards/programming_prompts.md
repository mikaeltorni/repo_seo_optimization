# SEO Scorecard — programming_prompts

- Canonical URL: <https://github.com/mikaeltorni/programming_prompts>
- Round: 10   Date: 2026-09-24   Score: 73.5/100 (59.5/81 raw, 0 penalty)
- Verdict: in progress; directory visibility is verified, while homepage, registry, and profile surfaces remain open.
- Public remote status: GitHub reports `master` pushed at 2026-09-24T12:53:08Z. The local default branch is two eval-only commits ahead of `origin/master`; this SEO round makes no target-repository changes.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | AI coding-agent prompts | Narrow query matching the repository's user-facing purpose. |
| Secondary | Codex skills; Claude Code plugins; reusable coding prompts; prompt engineering; developer workflow | Adjacent searches supported by the current project surface. |
| Long-tail | reusable prompts for coding agents; installable Codex skills; Claude Code plugin prompts; secure project setup prompts; conventional commit workflow prompt; test-driven refactoring prompt | Specific problem phrasings the documentation can answer truthfully. |
| Confusable with | generic programming prompts; unrelated prompt libraries; Claude Code marketplace catalogs | Names and adjacent projects that require clear positioning. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | gh repo view mikaeltorni/programming_prompts --json description → exact definitional About sentence is present | — |
| A2 | Topics | 4 | 4 | gh repo view mikaeltorni/programming_prompts --json repositoryTopics → 14 descriptive topics, including ai-coding-agents, claude-code-plugins, codex-skills, and coding-agent-prompts | — |
| A3 | Homepage URL | 2 | 0 | gh repo view mikaeltorni/programming_prompts --json homepageUrl → empty | User-owned: set a truthful project homepage or published docs URL. |
| A4 | Name fit | 3 | 2 | README.md:1 and repository name → descriptor-bearing H1 aligns the project name with its primary purpose | Repository name is serviceable but generic; keep the descriptor-bearing README/About positioning. |
| A5 | Social preview | 3 | 1.5 | `file docs/social-card.png` → PNG, 1280 × 640; visual inspection shows the project name and a concise purpose statement; `gh repo view mikaeltorni/programming_prompts --json usesCustomOpenGraphImage` → false | Half: a suitable image asset exists, but GitHub has no custom social preview set. Upload it through Settings → General → Social preview. |
| B1 | H1 | 3 | 3 | README.md:1 → descriptor-bearing H1 contains the primary project phrase | — |
| B2 | Value proposition | 3 | 3 | README.md opening paragraph → exact definition states what the project is and who it serves | — |
| B3 | Badges | 2 | 2 | README.md:3-6 → Last commit, commit activity, and issue-count Shields badges | — |
| B4 | Visual proof | 3 | 3 | README.md:9 and docs/content-flow.svg → accessible 1280×640 content-flow diagram appears immediately after the value proposition; SVG XML and local reference checks passed | — |
| B5 | Instant start | 2 | 2 | README.md:35-43 → clone plus sed quickstart produces the first useful skill output | — |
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
| D5 | Machine-readable metadata | 1 | 1 | CITATION.cff:1-12 → CFF 1.2.0 with abstract, author, repository-code, and MIT license | — |
| E1 | License | 3 | 3 | LICENSE.md and gh community profile → MIT License recognized remotely | — |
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
| H1 | Own-network cross-links | 3 | 3 | README.md:38-45 → descriptive links to prompt_engineering_for_software_development, prompt_challenge_generator, and coding_tools; each has a reciprocal link back in its README | — |
| H2 | Directories and lists | 3 | 3 | Fetched listings: [ClaudeAtlas setup-repository-guidelines](https://www.claudeatlas.com/skills/mikaeltorni/setup-repository-guidelines/) and [Awesome Claude Skills source catalog](https://chat2anyllm.github.io/awesome-claude-skills/) both list `mikaeltorni/programming_prompts` | — |
| H3 | Canonical write-up | 2 | 0 | No owner-controlled canonical write-up or pinned discussion was recorded | User-owned: publish a canonical technical write-up or pinned discussion. |
| H4 | Profile surfaces | 2 | 0 | No profile README or pinned-project evidence was recorded | User-owned: add profile README/pinned-project evidence. |
| I1 | Activity | 2 | 2 | `gh repo view mikaeltorni/programming_prompts --json pushedAt` → 2026-09-24T12:53:08Z; within the 90-day activity window | — |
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
| Set a truthful non-site About homepage, if one is selected | Repository metadata is a user-owned surface; GitHub Pages is out of scope by owner policy. | gh repo edit mikaeltorni/programming_prompts --homepage <stable-start-url> |
| Upload docs/social-card.png as the repository social preview | The social preview image can only be set through GitHub settings. | Settings -> General -> Social preview -> Upload docs/social-card.png (already 1280x640) |
| Publish a canonical write-up or pin the project on the owner profile, if desired | These public profile and publication changes require owner action. | Add a descriptive link to the project in the profile README, or publish a write-up linking to this repository. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-08-27 | 17/100 | Baseline audit recorded before this round's documentation and metadata changes. |
| 2 | 2026-08-27 | 59.5/100 | README navigation, community trust files, CI checks, machine-readable discovery metadata, and local license/documentation corrections were merged; remaining public-surface work is user-owned. |
| 3 | 2026-08-28 | 59.5/100 | Fresh inventory and SEO baseline re-audit; existing workflows were preserved and no CI work was added. |
| 4 | 2026-08-28 | 62.5/100 | Added an accessible above-fold content-flow diagram; remaining public-surface work is user-owned. |
| 5 | 2026-08-28 | 73/100 | Removed the README keyword-list block, added a reciprocal link to coding_tools, removed the SEO-round CI workflow, and built a docs/ GitHub Pages site (canonical, Open Graph/Twitter card, 1280x640 social card, robots.txt, sitemap.xml, llms.txt, SoftwareSourceCode + FAQPage JSON-LD); enabling Pages, the About homepage, and the social-preview upload remain user-owned. |
| 6 | 2026-08-28 | 74.5/100 | Fresh audit after the shared no-CI policy and reciprocal-link merge: confirmed 100% community health, full reciprocal network evidence, and local HTTP 200 for every docs-site resource. |
| 7 | 2026-08-28 | 72.2/100 | Removed the static docs site and llms.txt per owner policy; scored the site rows (D2, F1-F5) N/A and recorded the policy in the repository's AGENTS.md |
| 8 | 2026-09-19 | 69.8/100 | Applied the owner-wide community-file exclusion locally; E2-E4 are now N/A, and the local default-branch removal remains pending user-authorized push. |
| 9 | 2026-09-19 | 69.8/100 | Fresh re-audit after routing SEO scorecards through the private `seo_optimization` repository; the score is unchanged and this round's documentation correction remains pending push. |
| 10 | 2026-09-24 | 73.5/100 | Fresh audit corrected the directory-listing evidence from two live catalogs and refreshed the social-preview and activity evidence; no target-repository files changed. |
