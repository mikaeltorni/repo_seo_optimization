# SEO Scorecard — linux_codex_claude_code_tts_announcements

- Canonical URL: <https://github.com/mikaeltorni/linux_codex_claude_code_tts_announcements>
- Round: 3   Date: 2026-10-21   Score: 37.2/100 (27.5/74 raw, 0 penalty)
- Verdict: in progress
- Remote status: GitHub identifies immutable repository ID `R_kgDOS_lGWA` (REST numeric ID `1274627672`) as private, non-archived, and not a fork, with default branch `master`. The GitHub API SHA and freshly fetched TTS `origin/master` match `3bd305ef51496e1726db87c2448fdae89892616b` (2026-10-21, “merge: document complete standalone speech setup”); GitHub reports `pushedAt=2026-10-21T15:22:26Z`, a 133-character About definition, 13 topics, empty homepage, no custom Open Graph image, MIT license, no releases or tags, zero open issues or pull requests, discussions disabled, and a 445-line published README. The related private `installation_scripts` repo still serves `DEPENDENCIES.md` at SHA `127fe868ea862e68e6c9b4705fcd0437944e2137` without the backlink. The local target README/Cargo/social-card commit `99060eb7eb80b38712c4ced36d3ba568bcb98a93` and merge `26daab6`, plus the local dependency-map backlink commit `7bf9df86ee07d1c4dc0fa318ff6ea2b3e35b6cea` and merge `87225a3`, are each two commits ahead of their `origin/master`; no local content changes earn published-content points in this round.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | Linux TTS hooks for AI coding agents | Describes the platform, text-to-speech hook mechanism, and audience the repository directly serves. |
| Secondary | Claude Code voice notifications; Codex CLI speech hooks; Linux text-to-speech engine; Kokoro TTS CLI; coding-agent lifecycle announcements; standalone agent-tts | Matches the current CLI, hook integrations, and Kokoro engine described by the README and source entry points. |
| Long-tail | add spoken completion notifications to Claude Code on Linux; text-to-speech hooks for Codex CLI on Ubuntu; local Kokoro voice announcements for coding agents; use an agent-tts CLI without Agent Command Center; Linux voice notifications for Claude Code, Codex, and Cline; configure or disable AI coding-agent speech hooks | These queries describe the documented commands and supported integrations without claiming other platforms are tested. |
| Confusable with | [Claude Code Notification Hooks](https://github.com/adslaton/claude-notification-hooks), [agent-notify](https://github.com/paultendo/agent-notify), [AgentVox](https://github.com/mfelix/agentvox), [claudio](https://github.com/ctoth/claudio), and [jarvis-line](https://github.com/reitenji/jarvis-line) appear in current searches for audio feedback, speech, and coding-agent notifications. The upstream [Claude Code](https://code.claude.com/) and [Codex CLI](https://github.com/openai/codex) are coding agents; this repository supplies a separate Linux `agent-tts` engine and lifecycle hooks. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | `gh api repos/mikaeltorni/linux_codex_claude_code_tts_announcements --jq .description` returned the 133-character Linux TTS hook definition for developers using coding agents; it matches the published README's standalone speech engine and notify hooks at lines 3–10 in substance. | — |
| A2 | Topics | 4 | 4 | `gh api .../topics` returned 13 relevant lowercase topics: `agent-hooks`, `ai-agents`, `claude-code`, `claude-code-hooks`, `codex`, `codex-cli`, `kokoro`, `linux`, `python`, `rust`, `text-to-speech`, `tts`, and `voice-notifications`. Fresh requests to all 13 `github.com/topics/<topic>` pages returned HTTP 200. | — |
| A3 | Homepage URL | 2 | 0 | Current `gh repo view --json homepageUrl` returned an empty value; there is no owner-approved release or separate public start surface. | Set a homepage only after an owner-approved release or other live start surface exists. |
| A4 | Name fit | 3 | 1.5 | Published `README.md:1` uses “Linux Codex/Claude Code TTS Announcements”; published `Cargo.toml` names the package and binary `agent-tts`. The repo name is readable and signals TTS, but differs from the command users type. | Keep the current repository name; reconsider package naming only if an artifact is approved. |
| A5 | Social preview | 3 | 0 | `gh repo view` returned `usesCustomOpenGraphImage=false` and the account avatar as `openGraphImageUrl`. A 1280×640 PNG is prepared in local `master` but is not uploaded or published. | Upload the prepared `docs/social-card.png` through repository settings after publishing it. |
| B1 | H1 | 3 | 1.5 | Published README at SHA `3bd305e` has one H1, “Linux Codex/Claude Code TTS Announcements,” without a short Linux coding-agent TTS descriptor. | Publish the local README's descriptive H1. |
| B2 | Value proposition | 3 | 0 | Published README line 3 begins “Part of installation_scripts” and runs beyond 160 characters before its hook/engine description; the next paragraph calls the repo a “home” without defining its concrete behavior. | Publish the local first-sentence definition. |
| B3 | Badges | 2 | 0 | Published README at SHA `3bd305e` has zero badges. Three static, private-safe badges are prepared locally and their image URLs returned HTTP 200; the published README has not changed. | Publish the local badge block; keep private GitHub-specific dynamic Shields endpoints out. |
| B4 | Visual proof | 3 | 0 | The published README has zero embedded images and the published tree contains no project image. The accessible flow diagram and PNG are local-only. | Publish the local diagram and upload its PNG as the repository social preview. |
| B5 | Instant start | 2 | 0 | The published README has no install command or first-use example in its first 40 lines; its first code block starts at line 93. The new install command and three CLI examples passed with an isolated temporary `HOME` and audio suppressed, but remain unpublished. | Publish the verified local quick start. |
| B6 | Navigation | 2 | 0 | The published README has 445 lines and no contents row or section-anchor navigation. A local link row is verified but unpublished. | Publish the local navigation row. |
| C1 | Required sections | 3 | 1.5 | Published README has prerequisites, installation, usage examples, and feature/dependency details, but lacks dedicated configuration, FAQ, contributing, and license sections. | Publish the local configuration, FAQ, contribution, and license sections. |
| C2 | Heading semantics | 3 | 1.5 | Published README has one H1 and no skipped heading levels, but uses broad H2s including “Repository dependencies,” “What it does,” “Logging,” “Prerequisites,” “Installation,” and “Disclaimer.” | Publish the descriptive Linux TTS and coding-agent headings. |
| C3 | Keyword coverage | 3 | 1.5 | Published README uses Linux, text-to-speech, Claude Code, Codex, and hooks but does not carry “Linux TTS hooks for AI coding agents” consistently in its H1, opening, or two H2s. | Publish the local primary phrase and natural long-tail headings. |
| C4 | Runnable examples | 2 | 1 | The six published fenced blocks are all tagged `bash`. This round's isolated temporary-home run completed `bash install.sh --prepare-speech` and the three documented `agent-tts` voice/announce/clarify forms with `ATTS_NO_AUDIO=1`; other install and management command blocks were not all run on a clean Ubuntu image. | Verify the remaining documented command blocks and audible playback on a clean Ubuntu image. |
| C5 | Accessible references | 2 | 2 | The four published README URLs use descriptive link text. Authenticated `gh repo view` verified the three linked repositories are private and available; `gh api` fetched `installation_scripts/DEPENDENCIES.md`. The published README has no images or weak “here” links. | — |
| C6 | Positioning | 2 | 2 | Published README lines 16–33 call the engine standalone, distinguish optional Agent Command Center orchestration from speech, and explain direct CLI fallback; later text says it does not replace Codex/Claude binaries. | — |
| D1 | Question-shaped FAQ | 3 | 0 | Published README has no FAQ and no question-form heading; its troubleshooting heading is “Speech plays silently despite successful playback logs.” | Publish the local FAQ with six self-contained question-and-answer pairs. |
| D2 | `llms.txt` | 2 | N/A | Owner policy excludes `llms.txt`; README and About text carry the definition. | — |
| D3 | Definitional sentence | 2 | 0 | GitHub About still has the 133-character definition, but the published README at SHA `3bd305e` does not repeat it verbatim. The exact matching first sentence is local-only. | Publish the local README so About and README share the same definition. |
| D4 | Disambiguation | 2 | 2 | The published opening identifies a standalone speech engine and notify hooks for named agents; GitHub About defines a Linux TTS hook engine for coding-agent lifecycle updates, and current topics name Claude Code and Codex. These surfaces distinguish the project from upstream CLIs. | — |
| D5 | Machine-readable metadata | 1 | 0 | `git show origin/master:Cargo.toml` still says `Agent TTS command` and has no keywords, repository, readme, or license fields; `pyproject.toml` has no project description or keywords. New Cargo metadata is local-only. | Publish the local Cargo metadata. |
| E1 | License | 3 | 1.5 | `gh api repos/... --jq .license.spdx_id` returns `MIT`; the published `LICENSE.md` is MIT and the README disclaimer names it. Published Cargo/Python metadata has no license field and README has no license section. | Publish the local Cargo license field and README license section. |
| E2 | Community files | 2 | N/A | This is a private repository in explicit owner-only SEO review; public contribution and trust files are not required. | — |
| E3 | Templates | 2 | N/A | A public issue or pull-request intake surface would disclose this private repository. | — |
| E4 | Community Standards | 3 | N/A | GitHub community standards for public contribution intake are outside this private repository review. | — |
| F1 | Published site | 2 | N/A | Static docs sites and GitHub Pages are out of scope by owner policy. | — |
| F2 | Titles and descriptions | 2 | N/A | Static docs sites are out of scope by owner policy. | — |
| F3 | Share cards | 2 | N/A | Static docs sites are out of scope; the GitHub repository preview is measured under A5. | — |
| F4 | Crawlability | 2 | N/A | `robots.txt` and `sitemap.xml` are out of scope by owner policy. | — |
| F5 | Structured data | 2 | N/A | Static docs sites are out of scope by owner policy. | — |
| G1 | Published artifact | 3 | 0 | GitHub reports zero releases and tags; `cargo search agent-tts --limit 20` and AUR search have no matching project, while the exact PyPI and npm project names return 404. | Consider a release or registry only after approving a distribution channel. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No owner-published package or artifact exists to carry registry metadata. Local Cargo metadata is not published to any registry. | Reassess after an owner-approved distribution channel exists. |
| G3 | Releases | 2 | 0 | Authenticated release and tag APIs both returned 0; `CHANGELOG.md` is absent from published `master`. | Publish a versioned release only with owner approval. |
| G4 | Install parity | 2 | 0 | Installation is documented from a checkout, and there is no published package/release to compare against. | Reassess after a release or registry artifact exists. |
| H1 | Own-network cross-links | 3 | 1.5 | Published README links to three related private repositories. Fresh authenticated `gh api` output from the published `installation_scripts/DEPENDENCIES.md` names this repository in code formatting at lines 26, 68, and 125 but has no descriptive clickable backlink. The canonical private map now has a locally merged descriptive backlink, which is not on GitHub yet. | Publish the prepared private dependency-map link and keep reciprocal links off public surfaces. |
| H2 | Directories and lists | 3 | N/A | Public directory listings would disclose a private repository. | — |
| H3 | Canonical write-up | 2 | N/A | A public write-up would disclose a private repository. | — |
| H4 | Profile surfaces | 2 | N/A | Public profile promotion would disclose a private repository. | — |
| I1 | Activity | 2 | 2 | This round fetched `refs/heads/master`; GitHub API and `origin/master` both returned `3bd305ef51496e1726db87c2448fdae89892616b` (2026-10-21, “merge: document complete standalone speech setup”). The captured graph is below; `pushedAt=2026-10-21T15:22:26Z`. A fresh README scan found no stale “coming soon,” “work in progress,” or “WIP” claim. | — |
| I2 | Release cadence | 1 | 0 | Release and tag APIs returned 0; the published README does not say the project is stable and complete. | Reassess when a supported release or an explicit stability decision exists. |
| I3 | Triage | 1 | 1 | Authenticated GitHub API returned zero open issues, zero pull requests, and `open_issues_count=0`. | — |
| I4 | Entry point | 1 | 0 | `hasDiscussionsEnabled=false`, with no issues or discussions to pin; the published README has no opening quick start. | Add a pinned entry point only if the owner wants support intake on this private repo. |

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
| Publish the locally merged target README, metadata, and assets | The task is prohibited from pushing; GitHub still serves `3bd305e` and therefore cannot index the local improvements. | `git -C /home/mk/projects/linux_codex_claude_code_tts_announcements push origin master` |
| Publish the reciprocal link from the private dependency map | The SEO task leaves the related repository's remote untouched; its local `master` is two commits ahead and retains unrelated uncommitted work. | `git -C /home/mk/projects/installation_scripts push origin master` (pushes committed history only; existing working-tree edits remain uncommitted). |
| Upload a custom social preview | GitHub still serves the account avatar; the prepared image must be selected in repository settings after it is published. | Settings → General → Social preview → Upload `/home/mk/projects/linux_codex_claude_code_tts_announcements/docs/social-card.png` |
| Choose a release channel and homepage | Publishing an artifact or release is an external release decision; static docs sites are out of scope. | Owner decision draft: “Approve or decline a signed GitHub Release for agent-tts v0.1.0, including its artifacts and notes; if approved, use the latest release as the repository homepage.” |
| Verify actual audio on a clean Ubuntu VM | The current-round smoke used a temporary `HOME` on this host with `ATTS_NO_AUDIO=1`: installation and Kokoro synthesis succeeded, but it did not verify audible playback on a clean Ubuntu image. | In a fresh Ubuntu 24.04.4 VM with `ffmpeg` and `libportaudio2`, run `bash install.sh --prepare-speech`, `export PATH="$HOME/.local/bin:$PATH"`, then `agent-tts voice --text "The coding agent is ready." --voice af_sky`, `agent-tts announce --event finish --project-name "Demo project" --voice af_sky`, and `agent-tts clarify --project-name "Demo project" --voice af_sky`. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-10-21 | 29.1/100 | Registered the explicitly requested private repo and measured its published `master` baseline. |
| 2 | 2026-10-21 | 37.2/100 | Replaced the empty About text with a 133-character Linux TTS hook definition and added seven relevant topics; repository remains private. |
| 3 | 2026-10-21 | 37.2/100 | Re-audited every criterion and the published graph; improved the target README/Cargo metadata/card and the private dependency map locally. The score stays tied to GitHub's unchanged content until the owner publishes both branches. |
