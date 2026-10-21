# SEO Scorecard — linux_codex_claude_code_setup

- Canonical URL: <https://github.com/mikaeltorni/linux_codex_claude_code_setup>
- Round: 2   Date: 2026-10-21   Score: 68.9/100 (51/74 raw, 0 penalty)
- Verdict: in progress
- Remote status: GitHub identifies immutable repository `R_kgDOTAr_kw` as private, non-archived, and not a fork, with default branch `main`. Published HEAD and fetched `origin/main` match `6e5315f4ea0711e25e9879aeafbd216294226928` (2026-10-21, “Merge branch 'docs/linux_codex_claude_code_setup_seo-optimization-2026-10-21'”). GitHub reports `pushedAt` 2026-10-21T14:23:22Z, the 160-character About definition, 17 topics, empty homepage, no custom Open Graph image, MIT, 92 commits in the last 30 days, no releases/tags/open issues/open pull requests, and Discussions disabled. The published README is 673 lines and contains the new definition, badges, setup diagram, navigation, and FAQ. The local target `main` has four later SEO commits and clearer headings, but those changes are not on GitHub; existing user edits remain unstaged. Current GitHub visibility is private.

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
| A1 | About description | 3 | 3 | `gh api repos/mikaeltorni/linux_codex_claude_code_setup` returned “Linux Codex and Claude Code Setup is a Linux CLI installer for developers who need isolated accounts, selectable Codex sources, and programming-prompts plugins.” (160 characters); it matches published `README.md:3`. | — |
| A2 | Topics | 4 | 4 | `gh api repos/mikaeltorni/linux_codex_claude_code_setup/topics` returned 17 relevant lowercase topics covering Linux, CLI installation, Rust, Codex, Claude Code, agents, and plugins. | — |
| A3 | Homepage URL | 2 | 0 | GitHub API returned an empty `homepage`; static docs sites are out of scope and there is no release or separate start page. | Set a homepage only if an in-scope, live start surface or release is adopted. |
| A4 | Name fit | 3 | 1.5 | Published `README.md:1` names the Linux Codex and Claude Code setup and CLI installer. `Cargo.toml:2` names the package `codex-claude-setup`; the actual install entry point remains `bash install.sh`. The repo name is readable but does not match the package/command users type. | Decide whether a package or repository naming migration is worthwhile; do not rename without an owner decision. |
| A5 | Social preview | 3 | 1.5 | GitHub reports `usesCustomOpenGraphImage=false` and exposes the account avatar. Published SHA `6e5315f` contains `docs/social-card.png`, a legible 1280×640 project image, but it is not set as the repository preview. | Upload the existing image in repository settings. |
| B1 | H1 | 3 | 3 | Published `README.md:1` has one H1 with the canonical project name and the “Linux CLI Installer” descriptor. | — |
| B2 | Value proposition | 3 | 3 | The first prose sentence at published `README.md:3` is the concrete 160-character definition and matches About. | — |
| B3 | Badges | 2 | 1 | Published `README.md:7` has three informational badges with tracked SVGs and valid GitHub destinations. The activity badge says 90 while the current published branch has 92 commits in 30 days, so the snapshot is stale. | Publish the local 92-count badge update. |
| B4 | Visual proof | 3 | 3 | Published `README.md:11` embeds `docs/linux-cli-setup-flow.svg` above the fold with alt text describing component selection, user-local installation, account/plugin setup, and launch. | — |
| B5 | Instant start | 2 | 1 | Published `README.md:27-37` shows the install command and three first-use checks; `bash install.sh --barebones --help` returned the documented usage. The full install and version checks were not run in this audit because they install software into a user environment. | Verify the quick start in an isolated clean Ubuntu environment. |
| B6 | Navigation | 2 | 2 | Published `README.md:9` has a compact contents row for the 673-line page. | — |
| C1 | Required sections | 3 | 3 | Published README has substantive Features, Linux Codex and Claude Code installation, Usage, Configuration, seven-entry FAQ, Contributing, and MIT License sections; installation prerequisites are stated. | — |
| C2 | Heading semantics | 3 | 1.5 | Published SHA `6e5315f` has one H1 and valid H2/H3 levels, but broad headings include `Features`, `Quick start`, `FAQ`, `Contributing`, and `License`. The local target `main` now has descriptive heading replacements, not yet published. | Publish the local README heading update. |
| C3 | Keyword coverage | 3 | 3 | Published H1, first paragraph, and two H2s identify Linux Codex and Claude Code installation; the README naturally covers isolated accounts, npm/fork source selection, and programming-prompts plugins. | — |
| C4 | Runnable examples | 2 | 1 | All 19 fenced blocks are language-tagged, and the barebones help command passed. Not every install, generated-command, and VM example was executed in this audit. | Verify command examples in an isolated clean Ubuntu environment before claiming full runnable coverage. |
| C5 | Accessible references | 2 | 2 | Every external README URL fetched this round returned HTTP 200; GitHub API checks resolved private repo links, all relative targets exist at published SHA, image alt text is descriptive, and no weak “here” links were found. | — |
| C6 | Positioning | 2 | 2 | Published README says the core CLIs run independently, integrations are optional, and Agent Command Center features belong to that separate project rather than this installer. | — |
| D1 | Question-shaped FAQ | 3 | 3 | Published README has seven question-form FAQ headings; each answer is a self-contained two-sentence paragraph. | — |
| D2 | `llms.txt` | 2 | N/A | Owner policy excludes `llms.txt`; use the README and About text for the project definition. | — |
| D3 | Definitional sentence | 2 | 2 | Published `README.md:3` and the GitHub About text contain the same 160-character project definition; the evidence uses only README/About per owner policy. | — |
| D4 | Disambiguation | 2 | 2 | The published first paragraph identifies this as the Linux installer around vendor Codex and Claude Code tools; About and topics identify Linux, CLI, Codex, and Claude Code. | — |
| D5 | Machine-readable metadata | 1 | 1 | Published `Cargo.toml` has matching `description`, relevant `keywords`, repository URL, README path, and MIT license metadata. | — |
| E1 | License | 3 | 3 | GitHub reports SPDX `MIT`; published `LICENSE.md`, README License section, and `Cargo.toml` all identify MIT. | — |
| E2 | Community files | 2 | N/A | This is a private repository in owner-only review; public contribution and trust files are not applicable. | — |
| E3 | Templates | 2 | N/A | This private repository is not a public issue or pull-request intake surface. | — |
| E4 | Community Standards | 3 | N/A | Public Community Standards are outside this private repository review under owner policy. | — |
| F1 | Published site | 2 | N/A | Owner policy excludes static docs sites and GitHub Pages. | — |
| F2 | Titles and descriptions | 2 | N/A | Owner policy excludes static docs sites. | — |
| F3 | Share cards | 2 | N/A | Owner policy excludes static docs sites; repository preview is measured under A5. | — |
| F4 | Crawlability | 2 | N/A | Owner policy excludes `robots.txt` and `sitemap.xml`. | — |
| F5 | Structured data | 2 | N/A | Owner policy excludes static docs sites. | — |
| G1 | Published artifact | 3 | 0 | Published `Cargo.toml` sets `publish = false`; GitHub reports zero releases and tags. | Adopt and authorize a distribution channel only when a supported artifact is ready. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No package registry entry or published artifact exists; Cargo publication is disabled. | Reassess after an owner-approved package/release channel is chosen. |
| G3 | Releases | 2 | 0 | GitHub reports zero releases and tags; no release notes are published. | Publish a release only after the owner approves a stable version and artifact. |
| G4 | Install parity | 2 | 0 | No published release artifact exists to compare with the source installation instructions. | — |
| H1 | Own-network cross-links | 3 | 1.5 | Published README links to the private `installation_scripts` framework. The parent's authenticated `DEPENDENCIES.md` mentions this repo in code formatting, not as a clickable backlink; other related repos do not all link here. | Add reciprocal links only where safe and useful; do not expose this private repository from public projects. |
| H2 | Directories and lists | 3 | N/A | Listing a private repository in public directories would disclose it. | — |
| H3 | Canonical write-up | 2 | N/A | A public write-up would disclose a private repository. | — |
| H4 | Profile surfaces | 2 | N/A | Public profile promotion would disclose a private repository. | — |
| I1 | Activity | 2 | 2 | GitHub API and fetched `origin/main` match HEAD `6e5315f` (2026-10-21, “Merge branch 'docs/linux_codex_claude_code_setup_seo-optimization-2026-10-21'”); the branch has 92 commits since 2026-09-21 and no stale “coming soon” or WIP claim was found. `pushedAt` is 2026-10-21T14:23:22Z. | — |
| I2 | Release cadence | 1 | 0 | GitHub reports zero releases/tags, and the README does not claim that the software is stable and complete. | Reassess after the owner confirms a stable supported release. |
| I3 | Triage | 1 | 1 | `gh issue list --state open` and `gh pr list --state open` both returned zero results. | — |
| I4 | Entry point | 1 | 0 | Issues are enabled, Discussions are disabled, and there are no open issues to pin as a quick-start entry point. | Add and pin a quick-start issue only if the owner wants issue-based support for this private project. |

### Recent default-branch commit graph (I1 evidence)

Captured from `origin/main` after fetching `refs/heads/main`; the GitHub API SHA and local remote-tracking ref both matched `6e5315f4ea0711e25e9879aeafbd216294226928`. The four later commits in local target `main` are not part of this published graph.

Command:

```bash
git log --graph --oneline --date=short --no-decorate \
  --pretty=format:'%h %ad %s' -n 12 origin/main \
  | sed 's/[[:space:]]*$//'
```

Output:

```text
*   6e5315f 2026-10-21 Merge branch 'docs/linux_codex_claude_code_setup_seo-optimization-2026-10-21'
|\
| * 4346670 2026-10-21 docs(seo): improve Linux CLI setup discovery
|/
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
| Publish the locally refreshed target README | The target `main` is four commits ahead of GitHub; the activity badge and clearer headings are local only. Push requires owner authorization, and uncommitted installer/test/README changes will not be included. | `git -C /home/mk/projects/linux_codex_claude_code_setup push origin main` |
| Set the project-specific social preview | GitHub still exposes the account avatar; the owner must choose the repository preview image in settings. | Upload `/home/mk/projects/linux_codex_claude_code_setup/docs/social-card.png` (1280×640) under Repository Settings → General → Social preview. |
| Verify the full install quick start | The full installer and version checks were not run in the user's environment. B5/C4 need a clean Ubuntu VM with build prerequisites and isolated disk/home state. | In the documented clean Ubuntu test VM, run `bash scripts/verify_vm.sh`. |
| Choose a supported release channel and stability status | Cargo publishing is disabled and no release exists. A release or registry page could also supply the homepage, but it would publish an install artifact. | Owner decision draft: “I approve [GitHub Release or crates.io] for version [version] with [artifact and notes], and confirm whether the install surface is stable and complete.” |
| Approve a pinned support entry point | Issues are enabled but the repo has no support issue or discussion; creating and pinning one is an external write. | Draft title: “Quick start: install Codex and Claude Code on Linux”. Draft body: “Start with `bash install.sh --barebones --select codex_cli,claude_code`; use the README FAQ for account, source, and plugin choices.” |

## Round history
| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-10-21 | 33.8/100 | Added the explicitly requested private repository to continuous review and measured its published `main` baseline. |
| 2 | 2026-10-21 | 68.9/100 | Updated About/topics, README definition, badges, diagram, navigation, FAQ, license and manifest metadata. GitHub serves the SEO README commit at `6e5315f`; the refreshed 92-count badge and clearer headings remain in four local commits pending owner push. |
