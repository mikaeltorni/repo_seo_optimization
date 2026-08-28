# SEO Scorecard — programming_prompts

- Canonical URL: <https://github.com/mikaeltorni/programming_prompts>
- Round: 5   Date: 2026-08-28   Score: 73/100 (73/100 raw, 0 penalty; local candidate until push)
- Verdict: local baseline recorded; reciprocal cross-link improvement pending
- Public remote status: About description/topics are current; README, community files, workflows, and this scorecard are merged locally on master and remain unpushed.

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
| A5 | Social preview | 3 | 1.5 | docs/social-card.png generated at 1280x640 (`python3 -c 'from PIL import Image; print(Image.open("docs/social-card.png").size)'` → (1280, 640)), naming the project and what it does, and served as the docs-site og:image/twitter:image (HTTP 200); `gh repo view --json usesCustomOpenGraphImage` → false | Half: the asset exists and is wired into the site. User-owned: upload it as the repository social preview in GitHub settings. |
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
| D2 | llms.txt | 2 | 2 | llms.txt:1-40 → concise machine-readable definition, scope, canonical URL, and quickstart | — |
| D3 | Definitional sentence | 2 | 2 | README.md, llms.txt, and About → the same exact Name-is-category-for-audience sentence is repeated | — |
| D4 | Disambiguation | 2 | 2 | README.md/About/topics → project-specific positioning separates the name from adjacent or upstream projects | — |
| D5 | Machine-readable metadata | 1 | 1 | CITATION.cff:1-12 → CFF 1.2.0 with abstract, author, repository-code, and MIT license | — |
| E1 | License | 3 | 3 | LICENSE.md and gh community profile → MIT License recognized remotely | — |
| E2 | Community files | 2 | 2 | git ls-files CONTRIBUTING.md CODE_OF_CONDUCT.md SECURITY.md → all three project-specific files; public community API remains 42% until push | — |
| E3 | Templates | 2 | 2 | git ls-files .github → project-specific pull-request template and bug-report issue form | — |
| E4 | Community Standards | 3 | 3 | local community files are complete; gh community/profile currently reports 42% because local commits are not public yet | — |
| F1 | Published site | 2 | 1 | docs/index.html + .nojekyll committed on master and served locally (`python3 -m http.server` → HTTP 200 for /, robots.txt, sitemap.xml, llms.txt, social-card.png); GitHub Pages is not yet enabled, so the canonical URL is not live | Half: the site exists and validates, but is unpublished. User-owned: enable Pages for the docs/ folder on master. |
| F2 | Titles and descriptions | 2 | 2 | docs/index.html:6-7 — unique <title> measured at 52 chars (limit 60) and meta description at 129 chars (120-160 band), both checked by script this round | — |
| F3 | Share cards | 2 | 2 | docs/index.html:12-22 — og:type/site_name/title/description/url/image plus twitter:card=summary_large_image and twitter:image, all pointing at the 1280x640 card that returns HTTP 200 | — |
| F4 | Crawlability | 2 | 2 | docs/robots.txt (Allow + Sitemap line) and docs/sitemap.xml, parsed this round with ElementTree against the sitemaps.org 0.9 namespace; docs/index.html:8 carries <link rel="canonical"> | — |
| F5 | Structured data | 2 | 2 | Two application/ld+json blocks in docs/index.html parsed with json.loads this round: SoftwareSourceCode and FAQPage (5 questions), each question also asserted present in the visible page text | — |
| G1 | Published artifact | 3 | 0 | No GitHub release or independently published artifact was found for this repository | No further local action is warranted until the relevant external surface is available. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No registry metadata was found that mirrors this repository | Publish only if this project has a user-owned, stable ecosystem artifact. |
| G3 | Releases | 2 | 0 | gh release list → no published release | No further local action is warranted until the relevant external surface is available. |
| G4 | Install parity | 2 | 0 | No registry install command is available to execute for this repository | No further local action is warranted until the relevant external surface is available. |
| H1 | Own-network cross-links | 3 | 1.5 | README.md → descriptive links to programming_prompts, prompt_engineering_for_software_development, and prompt_challenge_generator; reciprocal research link is present | Add only relevant reciprocal project links as the owner network grows. |
| H2 | Directories and lists | 3 | 0 | No verified directory/list placement was recorded; submissions are external and user-owned | User-owned: submit to relevant directories/lists and record accepted URLs. |
| H3 | Canonical write-up | 2 | 0 | No owner-controlled canonical write-up or pinned discussion was recorded | User-owned: publish a canonical technical write-up or pinned discussion. |
| H4 | Profile surfaces | 2 | 0 | No profile README or pinned-project evidence was recorded | User-owned: add profile README/pinned-project evidence. |
| I1 | Activity | 2 | 2 | gh repo view mikaeltorni/programming_prompts --json pushedAt → 2026-08-26T21:37:42Z; within the 90-day activity window | — |
| I2 | Release cadence | 1 | 0 | gh release list → no release and no explicit stable-and-complete statement | Create a release only when the project has a stable distributable milestone. |
| I3 | Triage | 1 | 0 | gh issue list --state open → no open queue; no response-age evidence is available | Use the issue template and record response/closure evidence after public triage. |
| I4 | Entry point | 1 | 0 | No pinned issue/discussion pointing to the quickstart was recorded | User-owned: pin an issue/discussion that routes visitors to the verified quickstart. |

## Not applicable
| ID | Reason |
| --- | --- |
| — | No criteria were marked not applicable in Round 2; all rubric dimensions remain measurable. |

## Penalties
| ID | Penalty | Points | Evidence |
| --- | --- | ---: | --- |
| — | Broken links or missing images in the README or docs site | 0 | Local relative-file and heading-target audit found no broken README references; no docs site is published. |

## Pending user actions
| Action | Why it needs the user | Exact command / draft |
| --- | --- | --- |
| Push the verified local default-branch commits | This workflow does not push to remotes. | git -C /home/mk/projects/programming_prompts push origin master |
| Enable GitHub Pages for the docs/ folder | Publishing a site is a repository setting only the owner can change. | gh api -X POST repos/mikaeltorni/programming_prompts/pages -f 'source[branch]=master' -f 'source[path]=/docs' (or Settings -> Pages -> Deploy from branch -> master /docs) |
| Set the About homepage to the Pages URL, once the site is live | Repository metadata is a user-owned surface, and the URL 404s until Pages is enabled. | gh repo edit mikaeltorni/programming_prompts --homepage https://mikaeltorni.github.io/programming_prompts/ |
| Upload docs/social-card.png as the repository social preview | The social preview image can only be set through GitHub settings. | Settings -> General -> Social preview -> Upload docs/social-card.png (already 1280x640) |
| Publish directory/profile/write-up surfaces where appropriate | External submissions, profile edits, and publication require the owner's accounts and approval. | Record each accepted URL and status in this scorecard before counting it. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-08-27 | 17/100 | Baseline audit recorded before this round's documentation and metadata changes. |
| 2 | 2026-08-27 | 59.5/100 | README navigation, community trust files, CI checks, machine-readable discovery metadata, and local license/documentation corrections were merged; remaining public-surface work is user-owned. |
| 3 | 2026-08-28 | 59.5/100 | Fresh inventory and SEO baseline re-audit; existing workflows were preserved and no CI work was added. |
| 4 | 2026-08-28 | 62.5/100 | Added an accessible above-fold content-flow diagram; remaining public-surface work is user-owned. |
| 5 | 2026-08-28 | 73/100 | Removed the README keyword-list block, made the MIT license machine-detectable, added THIRD_PARTY_NOTICES.md, and built a docs/ GitHub Pages site (canonical, Open Graph/Twitter card, robots.txt, sitemap.xml, llms.txt, SoftwareSourceCode + FAQPage JSON-LD); publishing Pages remains user-owned. Own-network link baseline was re-measured; reciprocal links remain the next local action. |
