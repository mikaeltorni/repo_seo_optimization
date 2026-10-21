# SEO Scorecard — linux_codex_claude_code_setup

- Canonical URL: <https://github.com/mikaeltorni/linux_codex_claude_code_setup>
- Round: 1   Date: 2026-10-21   Score: 33.8/100 (25/74 raw, 0 penalty)
- Verdict: in progress
- Remote status: GitHub identifies immutable repository `R_kgDOTAr_kw` as private, non-archived, and not a fork, with default branch `main`. Published HEAD and fetched `origin/main` match `5afaaa8a1d17bd0d0989ee4b51e99f30f0b49803`. The About description is “Standalone Codex and Claude Code installation with programming_prompts plugin integration”; topics are `ai-agents`, `claude-code`, `cli`, `codex`, and `plugins`; homepage is empty; there is no custom Open Graph image; GitHub recognizes MIT. The published README is 600 lines with no badges, images, or navigation list. GitHub reports `pushedAt` 2026-10-21T13:20:11Z, 90 commits in the last 30 days, no releases or tags, no open issues or pull requests, and Discussions disabled.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | Linux Claude Code and Codex CLI installer | A focused description of the Linux setup repository for people installing both coding CLIs. Generic Claude Code and Codex searches are led by their official product documentation. |
| Secondary | Claude Code Linux installation; Codex CLI Linux setup; isolated Claude Code accounts; multiple Codex accounts on Linux; Codex npm or source installation; programming-prompts plugin setup | These terms correspond to selectable installer components and documented account, source, and plugin configuration. |
| Long-tail | install Claude Code and Codex CLI together on Linux; set up separate Claude Code and Codex accounts on Ubuntu; choose npm or a local Codex fork during Linux installation; configure programming-prompts plugins for Claude Code and Codex; install command-line coding agents without a system-wide installer | Each phrase describes existing installer behavior or its documented user configuration. |
| Confusable with | [Claude Code](https://code.claude.com/docs/en/getting-started), [OpenAI Codex CLI](https://github.com/openai/codex), and the owner's parent [installation_scripts](https://github.com/mikaeltorni/installation_scripts) project. This repository installs and configures those tools on Linux; it is not either upstream CLI. | The names Codex and Claude Code refer to upstream products, while the parent repository provides the broader setup framework. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 1.5 | `gh repo view --json description` returned “Standalone Codex and Claude Code installation with programming_prompts plugin integration” (89 characters). It identifies the software but does not say Linux or name its audience. | Align About with a concise Linux installer definition in the README. |
| A2 | Topics | 4 | 2 | `gh repo view --json repositoryTopics` returned five relevant topics: `ai-agents`, `claude-code`, `cli`, `codex`, `plugins`. Linux, implementation language, installer domain, and specific setup queries are missing. | Add relevant existing GitHub topics without removing current valid topics. |
| A3 | Homepage URL | 2 | 0 | `gh repo view --json homepageUrl` returned an empty value. Owner policy excludes a static docs site; there is no release or separate public start page. | Keep empty unless an in-scope start page or release is adopted. |
| A4 | Name fit | 3 | 1.5 | Published README H1 is `Linux Codex, Claude Code, Cline, Grok, and opencode Setup`; `Cargo.toml` names the unpublished package `codex-claude-setup`. The repository slug is descriptive but does not match a command users type. | Clarify installer identity in the title and About text; do not rename the repository. |
| A5 | Social preview | 3 | 0 | `gh repo view --json usesCustomOpenGraphImage,openGraphImageUrl` returned `false` and the account avatar URL. | Create a project-specific 1280×640 asset; upload it in repository settings. |
| B1 | H1 | 3 | 1.5 | Published `README.md:1` names Linux and the installed CLIs but ends in the generic descriptor “Setup”; it does not state CLI installer. | Add the primary installer phrase to the H1. |
| B2 | Value proposition | 3 | 1.5 | `README.md:3-10` starts with a parent-project fragment, followed by a generic installation summary; no concise definition is aligned with About. | Lead with one standalone definition matching About. |
| B3 | Badges | 2 | 0 | `rg '^\\[!\\[' README.md` found no badge block. Third-party Shields endpoints for private repositories cannot expose repository metrics. | Add local informational badge snapshots for commit, activity, and issue status. |
| B4 | Visual proof | 3 | 0 | The published README has no image, screenshot, GIF, or diagram. | Add an alt-described installation-flow diagram above the fold. |
| B5 | Instant start | 2 | 1 | The top 40 lines include barebones install commands, but no short first-use result example accompanies them. `bash install.sh --barebones --help` was run and returned the usage options. | Put a short verified help/first-use example next to the install command. |
| B6 | Navigation | 2 | 0 | The 600-line README has no contents list or compact section links. | Add compact top-level navigation. |
| C1 | Required sections | 3 | 1.5 | The README contains usage examples, installation instructions, configuration details, and MIT terms, but has no substantive Features, FAQ/Troubleshooting, Contributing, or License headings. | Add concise feature, installation, configuration, FAQ, contribution, and license sections. |
| C2 | Heading semantics | 3 | 1.5 | There is one H1 and headings use H2/H3 levels, but broad headings include `Usage`, `Tests`, and `Disclaimer`; the page lacks descriptive installation and configuration headings. | Use descriptive Linux CLI setup headings while preserving heading levels. |
| C3 | Keyword coverage | 3 | 0 | The H1 and opening mention products, but the primary phrase is absent from the first paragraph and two H2s. | Add the primary and related phrases naturally to the title, opening, and useful section headings. |
| C4 | Runnable examples | 2 | 1 | All 16 fenced blocks are language-tagged (`bash` or `text`). The safe help command works; not every documented installer or generated CLI example was executed in this audit. | Keep examples complete and verify the safe quick-start forms when updating them. |
| C5 | Accessible references | 2 | 2 | The published README has descriptive link labels and no image alt-text gaps. Every external URL returned HTTP 200; the private `installation_scripts` and public Codex fork targets were confirmed through authenticated `gh api` lookups. | — |
| C6 | Positioning | 2 | 2 | `README.md:161-166` says the core CLIs install independently and other integrations are optional; later text distinguishes the local Codex fork from npm installation. | — |
| D1 | Question-shaped FAQ | 3 | 0 | `rg '^#{2,6} .*\\?' README.md` found no question-form headings. | Add at least five concise question-and-answer entries for install and configuration choices. |
| D2 | `llms.txt` | 2 | N/A | Owner policy excludes `llms.txt`; use the README and About text for the project definition. | — |
| D3 | Definitional sentence | 2 | 0 | About describes standalone Codex and Claude Code installation, while the README opening uses a parent-project tagline and a separate summary. No shared definitional sentence exists. | Use the same truthful sentence in About and the README opening. |
| D4 | Disambiguation | 2 | 2 | About calls this an installation project, and the README H1/opening name the Linux setup scope and distinguish Codex and Claude Code as upstream CLIs. Topics include `claude-code`, `codex`, and `cli`. | — |
| D5 | Machine-readable metadata | 1 | 0 | `Cargo.toml` has no package `description` or `keywords`; it names the package `codex-claude-setup` and sets `publish = false`. | Add aligned descriptive metadata to the package manifest. |
| E1 | License | 3 | 1.5 | GitHub recognizes MIT, `LICENSE.md` contains the MIT License, and README disclaimer text names MIT. `Cargo.toml` has no `license` field. | Name MIT in the README License section and Cargo manifest. |
| E2 | Community files | 2 | N/A | This is a private repository in owner-only review; public contribution and trust files are not applicable. | — |
| E3 | Templates | 2 | N/A | This private repository is not a public issue or pull-request intake surface. | — |
| E4 | Community Standards | 3 | N/A | GitHub's community profile reports 42%; public community standards are outside this private repository review. | — |
| F1 | Published site | 2 | N/A | Owner policy excludes static docs sites and GitHub Pages. | — |
| F2 | Titles and descriptions | 2 | N/A | Owner policy excludes static docs sites. | — |
| F3 | Share cards | 2 | N/A | Owner policy excludes static docs sites; repository preview is measured under A5. | — |
| F4 | Crawlability | 2 | N/A | Owner policy excludes `robots.txt` and `sitemap.xml`. | — |
| F5 | Structured data | 2 | N/A | Owner policy excludes static docs sites. | — |
| G1 | Published artifact | 3 | 0 | `Cargo.toml` sets `publish = false`; GitHub reports zero releases and tags. | Consider a distributable only if the project adopts a supported release channel. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | The project has no published package registry or artifact metadata; Cargo publishing is disabled. | Reassess if a registry or distributable is adopted. |
| G3 | Releases | 2 | 0 | `gh release list` returned no releases and the GitHub tags endpoint returned zero tags. | Publish a release only when a supported stable artifact is ready. |
| G4 | Install parity | 2 | 0 | No release artifact exists to compare with the source installation instructions. | — |
| H1 | Own-network cross-links | 3 | 1.5 | README links to the owner's private `installation_scripts` framework; its authenticated `DEPENDENCIES.md` lists this repository. Other related projects do not all link back. | Add descriptive reciprocal links only where a repository relationship is genuinely useful and safe to disclose. |
| H2 | Directories and lists | 3 | N/A | Listing a private repository in public directories would disclose it. | — |
| H3 | Canonical write-up | 2 | N/A | A public write-up would disclose a private repository. | — |
| H4 | Profile surfaces | 2 | N/A | Public profile promotion would disclose a private repository. | — |
| I1 | Activity | 2 | 2 | Captured the published `origin/main` graph below. GitHub's API and fetched ref both identify HEAD `5afaaa8` (2026-10-21, “Merge Codex source installation documentation”); GitHub reports `pushedAt` 2026-10-21T13:20:11Z and the default branch has 90 commits dated within the last 30 days. | — |
| I2 | Release cadence | 1 | 0 | No releases or tags exist, and the README does not state that the software is stable and complete. | Add a release or stability statement only when the owner considers the install surface complete. |
| I3 | Triage | 1 | 1 | `gh issue list --state open` and `gh pr list --state open` both returned zero results. | — |
| I4 | Entry point | 1 | 0 | GitHub reports issues enabled but Discussions disabled; there is no pinned quick-start issue. | Create and pin a quick-start issue only if the owner wants issue-based support for this private project. |

### Recent default-branch commit graph (I1 evidence)

Captured from `origin/main` after fetching `refs/heads/main`; the GitHub API SHA and local remote-tracking ref both matched `5afaaa8a1d17bd0d0989ee4b51e99f30f0b49803`.

Command:

```bash
git log --graph --oneline --date=short --no-decorate \
  --pretty=format:'%h %ad %s' -n 12 origin/main \
  | sed 's/[[:space:]]*$//'
```

Output:

```text
*   5afaaa8 2026-10-21 Merge Codex source installation documentation
|\
| * e935cf2 2026-10-21 docs: document Codex npm and fork installation
* | 0d76a88 2026-10-21 Merge official npm Codex installation option
|\|
| * 969c8d2 2026-10-21 feat: support official npm Codex installation
* | 93bbb5b 2026-10-21 merge: document verified standalone VM installation
|\|
| * bf0fc66 2026-10-21 docs: record standalone VM verification
* | 72d4832 2026-10-21 merge: prepare verified V8 artifacts for standalone builds
|\|
| * 9da990b 2026-10-21 fix: prepare Codex V8 artifacts before native builds
* | 3223434 2026-10-21 merge: document standalone release installation
|\|
| * b18428e 2026-10-21 docs: document standalone release installation
* | ba9bb9f 2026-10-21 merge: preserve native provider launch environment
|\|
| * 7bfdedd 2026-10-21 fix: preserve local provider launch environment
```

## Not applicable
| ID | Reason |
| --- | --- |
| D2 | `llms.txt` is out of scope by owner policy; use README and About text for the definition. |
| E2 | Private owner-only review; public contribution and trust files are not required. |
| E3 | Private repository; public templates are not in scope. |
| E4 | Private repository; public Community Standards are not in scope. |
| F1 | Static docs sites are out of scope by owner policy. |
| F2 | Static docs sites are out of scope by owner policy. |
| F3 | Static docs sites are out of scope by owner policy; repository preview is scored under A5. |
| F4 | `robots.txt` and `sitemap.xml` are out of scope by owner policy. |
| F5 | Static docs sites are out of scope by owner policy. |
| H2 | Public directory listings would disclose a private repository. |
| H3 | A public write-up would disclose a private repository. |
| H4 | Public profile promotion would disclose a private repository. |

## Penalties
| ID | Penalty | Points | Evidence |
| --- | --- | ---: | --- |
| None | None | 0 | README links resolved by public HTTP fetches or authenticated GitHub lookups; no keyword stuffing, unsupported claims, badge wall, topic spam, artificial engagement, or missing images. |

## Pending user actions
| Action | Why it needs the user | Exact command / draft |
| --- | --- | --- |
| Upload a project-specific social preview | GitHub exposes only the account avatar; the owner must choose the repository preview image in settings. | Repository Settings → General → Social preview → Upload a 1280×640 image. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-10-21 | 33.8/100 | Added the explicitly requested private repository to continuous review and measured its published `main` baseline. |
