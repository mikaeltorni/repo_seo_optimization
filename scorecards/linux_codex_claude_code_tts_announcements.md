# SEO Scorecard — linux_codex_claude_code_tts_announcements

- Canonical URL: <https://github.com/mikaeltorni/linux_codex_claude_code_tts_announcements>
- Round: 2   Date: 2026-10-21   Score: 37.2/100 (27.5/74 raw, 0 penalty)
- Verdict: in progress
- Remote status: GitHub identifies immutable repository ID `R_kgDOS_lGWA` (REST numeric ID `1274627672`) as private, non-archived, and not a fork, with default branch `master`. The GitHub API SHA and fetched `origin/master` match `3bd305ef51496e1726db87c2448fdae89892616b` (2026-10-21, “merge: document complete standalone speech setup”). GitHub reports `pushedAt=2026-10-21T15:22:26Z`, a 133-character About definition, 13 topics, empty homepage, no custom Open Graph image, MIT license, no releases or tags, zero open issues or pull requests, no discussions, and a 445-line README. The published README describes the standalone `agent-tts` CLI and notify hooks for coding agents; no target README change is published in this round.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | Linux TTS hooks for AI coding agents | Describes the platform, text-to-speech hook mechanism, and audience the repository directly serves. |
| Secondary | Claude Code voice notifications; Codex CLI speech hooks; Linux text-to-speech engine; Kokoro TTS CLI; coding-agent lifecycle announcements; standalone agent-tts | Matches the current CLI, hook integrations, and Kokoro engine described by the README and source entry points. |
| Long-tail | add spoken completion notifications to Claude Code on Linux; text-to-speech hooks for Codex CLI on Ubuntu; local Kokoro voice announcements for coding agents; use an agent-tts CLI without Agent Command Center; Linux voice notifications for Claude Code, Codex, and Cline; configure or disable AI coding-agent speech hooks | These queries describe the documented commands and supported integrations without claiming other platforms are tested. |
| Confusable with | [Claude Code Notification Hooks](https://github.com/adslaton/claude-notification-hooks), [agent-notify](https://github.com/paultendo/agent-notify), and [AgentVox](https://github.com/mfelix/agentvox) serve nearby voice or notification use cases. The upstream [Claude Code](https://code.claude.com/) and [Codex CLI](https://github.com/openai/codex) are coding agents; this repository supplies a separate speech engine and hooks for them. | Search results for Linux coding-agent voice notifications surface hook and agent-notification projects; the README should say clearly that this repo adds speech to those agents rather than replacing them. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | `gh api repos/mikaeltorni/linux_codex_claude_code_tts_announcements --jq .description` returned “Linux Codex/Claude Code TTS Announcements is a Linux TTS hook engine that speaks lifecycle updates for developers using coding agents.” (133 characters); its substance matches the published README's standalone engine and hook definition at line 3. | — |
| A2 | Topics | 4 | 4 | `gh repo view --json repositoryTopics` returned 13 relevant lowercase topics: `agent-hooks`, `ai-agents`, `claude-code`, `claude-code-hooks`, `codex`, `codex-cli`, `kokoro`, `linux`, `python`, `rust`, `text-to-speech`, `tts`, and `voice-notifications`. Every topic page returned HTTP 200; the set covers platform, both implementation languages, coding agents, TTS, and long-tail hooks/notifications. | — |
| A3 | Homepage URL | 2 | 0 | GitHub API returned an empty `homepage`; the repository has no release page or separate start page. | Consider a homepage only after an owner-approved release or other live start surface exists. |
| A4 | Name fit | 3 | 1.5 | Published `README.md:1` uses “Linux Codex/Claude Code TTS Announcements”; `Cargo.toml:2-4` names the main package and binary `agent-tts`. The repository slug is understandable but differs from the command users type. | Keep the current name; review package naming only if a registry artifact is approved. |
| A5 | Social preview | 3 | 0 | Round 2 `gh repo view` still reports `usesCustomOpenGraphImage=false` and returns the account avatar at `openGraphImageUrl`; the published tree has no project image. | Prepare a 1280×640 project card and upload it through repository settings. |
| B1 | H1 | 3 | 1.5 | Published `README.md:1` has one H1 with the repository name but no separate short descriptor for Linux coding-agent TTS hooks. | Add a concise descriptor to the H1. |
| B2 | Value proposition | 3 | 0 | The first blockquote sentence begins “Part of installation_scripts” and exceeds the first 160 characters; the next sentence calls the repository a “home” without naming its concrete behavior. | Put one concrete, standalone definition in the first 160 characters of prose. |
| B3 | Badges | 2 | 0 | The published README still has no badges. In Round 2 the GitHub-specific Shields endpoints returned HTTP 200 SVGs labeled “repo not found” for this private repository. | Add private-safe informational badges and verify the image URLs and authenticated destinations. |
| B4 | Visual proof | 3 | 0 | The published README embeds no image or diagram; the repository has no image assets. | Add an accessible diagram showing the agent hook, `agent-tts`, Kokoro synthesis, and Linux playback. |
| B5 | Instant start | 2 | 0 | No install command or three-line first-use example appears in the first 40 rendered lines; the first fenced command block is at `README.md:93`. | Put a tested install command and short first-use example near the opening. |
| B6 | Navigation | 2 | 0 | The published README is 445 lines and has no contents link or table of contents. | Add a compact navigation row or table of contents. |
| C1 | Required sections | 3 | 1.5 | `README.md` has prerequisites, installation, examples, and feature/dependency material, but no substantive FAQ, contributing, or dedicated license section; configuration is scattered through installation text. | Add concise configuration, FAQ, contribution guidance, and license sections. |
| C2 | Heading semantics | 3 | 1.5 | The README has one H1 and no skipped heading levels. Broad headings include “Repository dependencies,” “What it does,” “Logging,” “Prerequisites,” “Installation,” and “Disclaimer.” | Rename headings into descriptive Linux TTS and coding-agent phrases. |
| C3 | Keyword coverage | 3 | 1.5 | The README names text-to-speech, Linux, Claude Code, Codex, and hooks, but its H1 and first paragraph do not establish a consistent primary phrase, and no two H2s carry it. | Use the primary phrase naturally in the H1, opening, and at least two H2s; add relevant long-tail wording. |
| C4 | Runnable examples | 2 | 1 | All six published fenced blocks are tagged `bash`; Round 2 reran `bash install.sh --help` and `bash install.sh --list-components` successfully. The remaining install and speech examples were not run in a clean isolated Ubuntu environment. | Verify the documented setup and examples in an isolated environment. |
| C5 | Accessible references | 2 | 2 | The four published README links have descriptive anchor text. Public unauthenticated `curl` requests return 404 because the linked repositories are private; authenticated Round 2 `gh api` requests reverified the three repository destinations and `installation_scripts/DEPENDENCIES.md`. No images or weak “here” links are present. | — |
| C6 | Positioning | 2 | 2 | `README.md:20-33` says the engine is standalone, separates optional Agent Command Center orchestration from speech, and explains the direct CLI fallback. | — |
| D1 | Question-shaped FAQ | 3 | 0 | There is no FAQ section or question-form heading; the troubleshooting heading is “Speech plays silently despite successful playback logs.” | Add at least five concise, self-contained user-question answers. |
| D2 | `llms.txt` | 2 | N/A | Owner policy excludes `llms.txt`; README and About text carry the definition. | — |
| D3 | Definitional sentence | 2 | 0 | GitHub About now contains the definition, but published README SHA `3bd305e` does not repeat it verbatim. | Add the same definition to the README and keep both copies identical. |
| D4 | Disambiguation | 2 | 2 | The published first paragraph describes a standalone speech engine and notify hooks for named upstream agents; Round 2 About says it is a Linux TTS hook engine for coding-agent lifecycle updates; topics name Claude Code and Codex. Together these surfaces distinguish the hook engine from the upstream CLIs. | — |
| D5 | Machine-readable metadata | 1 | 0 | `Cargo.toml:2-4` says only “Agent TTS command” and has no keywords or repository/license metadata; `pyproject.toml` has no description or keywords. | Align the Cargo package description and keywords with About and the README. |
| E1 | License | 3 | 1.5 | GitHub recognizes SPDX `MIT`; published `LICENSE.md` is the MIT License and the README disclaimer names MIT. Neither Cargo nor Python project metadata declares the license, and the README has no license section. | Add the MIT license field to package metadata and a short README license section. |
| E2 | Community files | 2 | N/A | This is a private repository in explicit owner-only SEO review; public contribution and trust files are not required. | — |
| E3 | Templates | 2 | N/A | A public issue or pull-request intake surface would disclose this private repository. | — |
| E4 | Community Standards | 3 | N/A | GitHub community standards for public contribution intake are outside this private repository review. | — |
| F1 | Published site | 2 | N/A | Static docs sites and GitHub Pages are out of scope by owner policy. | — |
| F2 | Titles and descriptions | 2 | N/A | Static docs sites are out of scope by owner policy. | — |
| F3 | Share cards | 2 | N/A | Static docs sites are out of scope; the GitHub repository preview is measured under A5. | — |
| F4 | Crawlability | 2 | N/A | `robots.txt` and `sitemap.xml` are out of scope by owner policy. | — |
| F5 | Structured data | 2 | N/A | Static docs sites are out of scope by owner policy. | — |
| G1 | Published artifact | 3 | 0 | GitHub reports no releases or tags, and no package is listed in a language registry. | Consider a release or registry only after approving a distribution channel. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No published package or artifact exists to carry registry metadata. | Reassess after an owner-approved distribution channel exists. |
| G3 | Releases | 2 | 0 | `gh release list` and `git tag --sort=-creatordate` returned no releases or tags; there is no changelog. | Publish a versioned release only with owner approval. |
| G4 | Install parity | 2 | 0 | Installation is documented from a checkout, but no published artifact exists for parity comparison. | Reassess after a release or registry artifact exists. |
| H1 | Own-network cross-links | 3 | 1.5 | The README links to the private `installation_scripts`, `linux_installation_scripts_functions`, and `linux_codex_claude_code_setup` repositories. The authenticated `installation_scripts/DEPENDENCIES.md` names this repo in code formatting, not as a descriptive clickable backlink. | Add reciprocal links only within approved private repositories; never expose this repo from a public surface. |
| H2 | Directories and lists | 3 | N/A | Public directory listings would disclose a private repository. | — |
| H3 | Canonical write-up | 2 | N/A | A public write-up would disclose a private repository. | — |
| H4 | Profile surfaces | 2 | N/A | Public profile promotion would disclose a private repository. | — |
| I1 | Activity | 2 | 2 | GitHub API SHA and fetched `origin/master` match `3bd305ef51496e1726db87c2448fdae89892616b` (2026-10-21, “merge: document complete standalone speech setup”); the branch has commits within 90 days and no stale “coming soon” or WIP claim was found. GitHub reports `pushedAt=2026-10-21T15:22:26Z`. | — |
| I2 | Release cadence | 1 | 0 | There is no release or tag, and the README does not say the project is stable and complete. | Reassess when a supported release or an explicit stability decision exists. |
| I3 | Triage | 1 | 1 | Authenticated GitHub API lists zero issues and zero pull requests; `open_issues_count=0`. | — |
| I4 | Entry point | 1 | 0 | The repository has no issues or discussions, and no pinned quick-start entry point exists. | Create a pinned quick-start only if the owner wants support intake on this private repo. |

### Recent default-branch commit graph (I1 evidence)

Captured from `origin/master` after fetching `refs/heads/master`; the GitHub API SHA and local remote-tracking ref matched `3bd305ef51496e1726db87c2448fdae89892616b`.

Command:

```bash
git log --graph --oneline --date=short --no-decorate \
  --pretty=format:'%h %ad %s' -n 12 origin/master \
  | sed 's/[[:space:]]*$//'
```

Output:

```text
*   3bd305e 2026-10-21 merge: document complete standalone speech setup
|\
| * 27b7660 2026-10-21 docs: explain complete standalone speech setup
* | 1d93d94 2026-10-21 merge: repair standalone greeting speech
|\|
| * a469b87 2026-10-21 fix: enable standalone hook speech without ACC
* | 9de9049 2026-10-21 merge: document optional native harness installation
|\|
| * 24625c5 2026-10-21 docs: explain optional native harness installation
* | f45c576 2026-10-21 merge: offer optional native harness installation
|\|
| * 546a990 2026-10-21 feat: offer optional Codex and Claude installation
|/
*   0411fe3 2026-10-20 merge: document harness voice installation
|\
| * e02c01c 2026-10-20 docs: describe harness voice selection and ACC lifecycle
* | 1c3952a 2026-10-20 merge: support disabling optional harness hook integration
|\|
| * 4d8668a 2026-10-20 feat: support disabling optional harness hook integration
```

## Not applicable
| ID | Reason |
| --- | --- |
| D2 | `llms.txt` is out of scope by owner policy; README and About carry the definition. |
| E2 | Private owner-only review; public contribution and trust files are not required. |
| E3 | A public contribution template would disclose the private repository. |
| E4 | Public Community Standards are outside this private repository review. |
| F1 | Static docs sites are out of scope by owner policy. |
| F2 | Static docs sites are out of scope by owner policy. |
| F3 | Static docs sites are out of scope; repository preview is measured under A5. |
| F4 | `robots.txt` and `sitemap.xml` are out of scope by owner policy. |
| F5 | Static docs sites are out of scope by owner policy. |
| H2 | Public directory listings would disclose a private repository. |
| H3 | A public write-up would disclose a private repository. |
| H4 | Public profile promotion would disclose a private repository. |

## Penalties
| ID | Penalty | Points | Evidence |
| --- | --- | ---: | --- |
| None | None | 0 | No keyword stuffing, unsupported claim, badge wall, topic spam, artificial engagement, or broken authenticated README link was found. |

## Pending user actions
| Action | Why it needs the user | Exact command / draft |
| --- | --- | --- |
| Choose a release channel and homepage | Publishing an artifact or release is an external release decision; static docs sites are out of scope. | Owner decision draft: “Approve or decline a signed GitHub Release for agent-tts v0.1.0, including its artifacts and notes; if approved, use the latest release as the repository homepage.” |
| Upload a custom social preview | GitHub reports no custom image; the 1280×640 project card must be selected in repository settings after it is prepared. | Repository Settings → General → Social preview → Upload an image (the SEO task will provide the local card file). |
| Verify the full install and spoken quick start in a clean environment | The full installer writes user configuration and provisions runtime/model assets; this host is not a clean Ubuntu VM. | In an isolated Ubuntu 24.04 environment, run `bash install.sh --prepare-speech`, then the README's three-line `agent-tts` example. |
| Add reciprocal private-project links | The parent dependency map mentions this repo without a clickable backlink; changing another repository requires a separate task checkout and delivery. | Draft for an approved private dependency page: `[Linux TTS announcements for coding agents](https://github.com/mikaeltorni/linux_codex_claude_code_tts_announcements)`. Do not place this link on a public repository. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-10-21 | 29.1/100 | Registered the explicitly requested private repo and measured its published `master` baseline. |
| 2 | 2026-10-21 | 37.2/100 | Replaced the empty About text with a 133-character Linux TTS hook definition and added seven relevant topics; repository remains private. |
