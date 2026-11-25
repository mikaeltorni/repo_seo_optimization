# SEO Scorecard — programming_prompts

- Canonical URL: <https://github.com/mikaeltorni/programming_prompts>
- Round: 11   Date: 2026-11-25   Score: 69.8/100 (56.5/81 raw, 0 penalty)
- Verdict: in progress
- Public remote status: `master` at `53a7f18d190d18b3f2935e97e36b76fb05b950be`. Audited before the current documentation improvement.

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
| A1 | About description | 3 | 3 | Live About exactly matches README.md:7 (144 characters). | — |
| A2 | Topics | 4 | 4 | GitHub returns 14 descriptive topics including codex-skills, claude-code-plugins, coding-agent-prompts, and developer-tools. | — |
| A3 | Homepage URL | 2 | 0 | GitHub About homepage is empty. | Set the homepage when an in-scope artifact or registry page is available. |
| A4 | Name fit | 3 | 1.5 | The slug identifies prompt content. README.md:1 scopes it to AI coding agents. | Keep the descriptor in the opening. |
| A5 | Social preview | 3 | 1.5 | GitHub reports usesCustomOpenGraphImage=false. Published docs/social-card.png is 1280 × 640. | Set the prepared image in GitHub settings. |
| B1 | H1 | 3 | 3 | README.md:1 has one H1 with the project name and AI Coding-Agent Prompts. | — |
| B2 | Value proposition | 3 | 3 | README.md:7 tells Codex and Claude Code users what the library provides. | — |
| B3 | Badges | 2 | 2 | Published README.md:3–5 uses three live Shields badge URLs and checked GitHub destinations. | — |
| B4 | Visual proof | 3 | 3 | README.md:9 embeds the source-to-skill flow diagram with descriptive alt text. | — |
| B5 | Instant start | 2 | 1 | The documented fresh clone and sed produce the testing skill. Quickstart begins at README.md:52. | Move the verified quickstart to the opening. |
| B6 | Navigation | 2 | 2 | README.md:20–29 links the longer guide's major sections. | — |
| C1 | Required sections | 3 | 3 | README.md includes features, installation and usage, configuration, FAQ, contributing, and license. | — |
| C2 | Heading semantics | 3 | 3 | Rendered heading tree contains 1 H1, 18 H2s, 19 H3s and no skipped level. | — |
| C3 | Keyword coverage | 3 | 3 | Primary wording appears in the H1, definition, features heading and installation heading. Related headings cover plugins, direct skills, and dispatch skills. | — |
| C4 | Runnable examples | 2 | 1 | Twelve rendered fenced examples include one untagged block. Fresh clone and first skill inspection ran successfully. | Identify the untagged example and preserve its content. |
| C5 | Accessible references | 2 | 2 | All 39 rendered links and image references resolved. The flow diagram has descriptive alt text. | — |
| C6 | Positioning | 2 | 2 | README.md FAQ distinguishes source skills and plugins from the installer-owned marketplace. | — |
| D1 | Question-shaped FAQ | 3 | 3 | Six rendered FAQ question headings address discovery, packaging, audits, and CLI validation. | — |
| D2 | llms.txt | 2 | N/A | Owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 2 | GitHub About, README.md:7 and CITATION.cff abstract carry the same definition. | — |
| D4 | Disambiguation | 2 | 2 | GitHub About and topics distinguish an AI coding-agent prompt library. README.md describes Codex and Claude Code workflows and the separate installer ownership. | — |
| D5 | Machine-readable metadata | 1 | 1 | Published CITATION.cff provides a matching abstract and repository URL, with version 1.2.0 and MIT. | — |
| E1 | License | 3 | 3 | GitHub reports SPDX MIT; LICENSE.md, README License, and CITATION.cff agree. | — |
| E2 | Community files | 2 | N/A | Central owner policy excludes the community files and checklist. | — |
| E3 | Templates | 2 | N/A | Central owner policy excludes the community files and checklist. | — |
| E4 | Community Standards | 3 | N/A | Central owner policy excludes the community files and checklist. | — |
| F1 | Published site | 2 | N/A | Central owner policy excludes an independent docs site. | — |
| F2 | Titles and descriptions | 2 | N/A | Central owner policy excludes an independent docs site. | — |
| F3 | Share cards | 2 | N/A | Central owner policy excludes an independent docs site. | — |
| F4 | Crawlability | 2 | N/A | Central owner policy excludes an independent docs site. | — |
| F5 | Structured data | 2 | N/A | Central owner policy excludes an independent docs site. | — |
| G1 | Published artifact | 3 | 0 | GitHub lists zero releases/tags. The project supplies per-plugin source manifests. | Choose a supported distributable milestone with the owner. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | Per-plugin manifests are tracked. No GitHub release or external registry page describes the whole library. | Check metadata parity once a release artifact exists. |
| G3 | Releases | 2 | 0 | Authenticated GitHub release and tag lists are both empty. | Draft versioned release notes when a suitable milestone exists. |
| G4 | Install parity | 2 | 0 | The native skill files are available from a fresh clone. No release artifact was available to verify. | Verify the install path against any future release artifact. |
| H1 | Own-network cross-links | 3 | 1.5 | Verified reciprocal README links with the prompt engineering thesis, Prompt Challenge Generator, and Coding Tools. CLI Setup also links to this source. | Link to the public CLI Setup install section from this source. |
| H2 | Directories and lists | 3 | 3 | ClaudeAtlas and Awesome Claude Skills both returned pages linking to mikaeltorni/programming_prompts. | — |
| H3 | Canonical write-up | 2 | 0 | Current README and profile show no standalone canonical write-up or pinned discussion. | Prepare a technical note only when there is a distinct audience and approved placement. |
| H4 | Profile surfaces | 2 | 0 | Project profile pin and profile README placement have not been verified. | Verify profile placement if this project is selected as a flagship. |
| I1 | Activity | 2 | 2 | GitHub HEAD 53a7f18 (2026-11-24, Merge branch 'fix/programming_prompts_separate-policy-backfills') matches origin/master. pushedAt=2026-11-24T17:04:27Z. See graph below. | — |
| I2 | Release cadence | 1 | 0 | Zero releases, and README describes the library as a work in progress. | Record a stable milestone when ready. |
| I3 | Triage | 1 | 1 | The combined open GitHub issues and PR endpoint returned zero records. | — |
| I4 | Entry point | 1 | 0 | GitHub GraphQL returned zero pinned issues. | Record a quickstart entry point if owner authorizes an issue or discussion. |

### Recent default-branch commit graph (I1 evidence)

GitHub API and fetched `origin/master` resolve to `53a7f18d190d18b3f2935e97e36b76fb05b950be`.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   53a7f18 2026-11-24 Merge branch 'fix/programming_prompts_separate-policy-backfills'
|\
| * 03c7afa 2026-11-24 fix: align shared workflow installation metadata
* | 1f9a75a 2026-11-24 Merge branch 'fix/programming_prompts_separate-policy-backfills'
|\|
| * 6aa4927 2026-11-24 docs: explain policy backfill delivery
* | 87bca0c 2026-11-24 Merge branch 'fix/programming_prompts_separate-policy-backfills'
|\|
| * 62fef87 2026-11-24 fix: defer delivery of policy backfills
* | 19dee41 2026-11-24 Merge branch 'fix/programming_prompts_separate-policy-backfills'
|\|
| * 80b7346 2026-11-24 fix: commit policy backfills separately
|/
*   5349c50 2026-11-24 Merge external workflow documentation
|\
| * 46d9d44 2026-11-24 docs: explain where workflow plans are stored
* | 011ca88 2026-11-24 Merge external workflow plan guidance
|\|
| * 2582d76 2026-11-24 fix: require external workflow plans
|/
```

### Verified local README update

Commit `790b363` is merged into local `master` at `e1dd05d`. The verified skill example opens the README, the new CLI Setup link resolves to the documented installation section, and all rendered fenced blocks declare a language. The measured GitHub branch still serves `53a7f18`.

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
| None | None | 0 | No broken links or other confirmed penalty instances in the measured README. |

## Pending user actions
| Action | Reason | Exact command or draft |
| --- | --- | --- |
| Set social preview | The card is ready and GitHub shows its generated preview. | Upload `docs/social-card.png` in Settings → General → Social preview. |
| Review publication milestones | A release, pinned issue and profile changes require an owner decision. | Prepare the first release around the independently verified skill source bundle. |

| Publish the verified documentation commit | GitHub still serves `53a7f18d1`. This candidate contains only the checked README and required documentation assets. | `git -C /home/mk/.local/state/mt-stack-public-seo.kwXNHpGZ/public-docs-candidates.2qqqImg5/programming_prompts/checkout push https://github.com/mikaeltorni/programming_prompts.git 9cd7adf7aee4188f4e3d6a47dfdd8e20e8f238e1:refs/heads/master` |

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
| 11 | 2026-11-25 | 69.8/100 | Rechecked public metadata, exact default-branch graph, rendered links, directory entries, and quickstart. Verified local README improvement at `790b363`. |
