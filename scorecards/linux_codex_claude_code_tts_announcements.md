# SEO Scorecard — linux_codex_claude_code_tts_announcements

- Canonical URL: <https://github.com/mikaeltorni/linux_codex_claude_code_tts_announcements>
- Round: 5   Date: 2026-11-25   Score: 53.1/100 (45/81 raw, 2 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `55b681d292714958b8b6cb6390de99b7d7476694`. Immutable GitHub ID `R_kgDOS_lGWA`.

## Keyword model

| Role | Terms | Why |
| --- | --- | --- |
| Primary | Linux TTS hook engine | Describes the installer or runtime that exists today. |
| Secondary | Kokoro, notify hooks, Linux audio, Codex CLI, Claude Code | Reflects the public README and component interface. |
| Long-tail | hear when Codex finishes on Linux; Claude Code voice notifications; Kokoro agent speech; local lifecycle audio; configure speech speed and volume | Specific tasks users can search for. |
| Confusable with | Desktop notifications and general-purpose TTS libraries | Public web queries revealed related alternatives. Combined exact-slug searches returned no results on 2026-11-25. This observation is limited to the queries tested. |

## Criteria

| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | --- | --- | --- | --- |
| A1 | About description | 3 | 3 | GitHub About: Linux Codex/Claude Code TTS Announcements is a Linux TTS hook engine that speaks lifecycle updates for developers using coding agents.; exact published README match: True. | — |
| A2 | Topics | 4 | 4 | GitHub topics (13): agent-hooks, ai-agents, claude-code, claude-code-hooks, codex, codex-cli, kokoro, linux, python, rust, text-to-speech, tts, voice-notifications. | — |
| A3 | Homepage URL | 2 | 1 | GitHub homepage: https://github.com/mikaeltorni/linux_codex_claude_code_tts_announcements/blob/master/README.md#quick-start; HTTP status 200. GitHub README section serves as the start point. | A versioned release or registry page requires an artifact decision. |
| A4 | Name fit | 3 | 1.5 | Published slug `linux_codex_claude_code_tts_announcements`; public entrypoint uses install.sh or a separate executable name. | Retain the existing name and describe the entrypoint in the README. |
| A5 | Social preview | 3 | 0 | GraphQL usesCustomOpenGraphImage=False. | Use the reviewed local preview asset in the repository settings. |
| B1 | H1 | 3 | 3 | Published H1: Linux Codex/Claude Code TTS Announcements — Linux TTS Hooks for AI Coding Agents. | — |
| B2 | Value proposition | 3 | 3 | Published README definition and About exact match: True. | — |
| B3 | Badges | 2 | 1 | 3 badge images found: https://img.shields.io/badge/Last%20commit-Oct%2021%2C%202026-blue?style=flat-square, https://img.shields.io/badge/Commit%20activity-active%20this%20month-brightgreen?style=flat-square, https://img.shields.io/badge/Issues-0%20open-lightgrey?style=flat-square. Activity snapshot badges can go stale. | Publish the verified dynamic activity badges. |
| B4 | Visual proof | 3 | 3 | Published visual in first 40 lines: docs/social-card.png. | — |
| B5 | Instant start | 2 | 1 | Read the published opening and Ubuntu VM release checks. The full clone and catalog quickstart is only credited from published docs. | Publish the Ubuntu-verified catalog quickstart. |
| B6 | Navigation | 2 | 2 | 585 README lines with 9 early anchor links. | — |
| C1 | Required sections | 3 | 1.5 | Published sections include Quick start, Linux TTS engine and hook dependencies, Linux TTS features for coding agents, Using the standalone `agent-tts` CLI, Configuration: Linux TTS voices and playback, TTS logging and diagnostics, Linux speech prerequisites, Installing Linux TTS hooks. | Keep substantive features, setup, usage and help easy to find. |
| C2 | Heading semantics | 3 | 1.5 | 1 H1 with first heading levels h1, h2, h2, h2, h2, h2, h3, h3, h2, h2. | Improve heading structure while preserving existing anchors. |
| C3 | Keyword coverage | 3 | 1.5 | Primary phrase Linux TTS hook engine; exact definition and heading coverage checked separately. | Publish the task-specific wording without repeating terms for ranking. |
| C4 | Runnable examples | 2 | 1 | 9/9 fences are language-tagged. The Ubuntu VM checked the component query. | Verify examples within their documented installation environments. |
| C5 | Accessible references | 2 | 1 | 20 rendered references; broken or private: https://github.com/mikaeltorni/installation_scripts, https://github.com/mikaeltorni/installation_scripts/blob/master/DEPENDENCIES.md; inconclusive: https://github.com/mikaeltorni/linux_codex_claude_code_tts_announcements/commits/master. | Publish the verified public links and retry unresolved destinations. |
| C6 | Positioning | 2 | 1 | Published scope, setup prerequisites and audience reviewed. | Publish the new use-case guidance. |
| D1 | Question-shaped FAQ | 3 | 1.5 | 7 question headings in published README. | Publish the project-specific FAQ where it is still local. |
| D2 | `llms.txt` | 2 | N/A | Owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 2 | Full About sentence present in published README: True. | — |
| D4 | Disambiguation | 2 | 2 | Compared against Desktop notifications and general-purpose TTS libraries; publisher, purpose and platform were reviewed. | — |
| D5 | Machine-readable metadata | 1 | 1 | Published package description and keywords exact and in scope: True. | — |
| E1 | License | 3 | 3 | GitHub identified MIT License. Root LICENSE.md and DISCLAIMER.md present: True. | — |
| E2 | Community files | 2 | N/A | Owner policy excludes community and contribution files. | — |
| E3 | Templates | 2 | N/A | Owner policy excludes community and contribution files. | — |
| E4 | Community Standards | 3 | N/A | Owner policy excludes community and contribution files. | — |
| F1 | Published site | 2 | N/A | Owner policy excludes independent docs sites. | — |
| F2 | Titles and descriptions | 2 | N/A | Owner policy excludes independent docs sites. | — |
| F3 | Share cards | 2 | N/A | Owner policy excludes independent docs sites. | — |
| F4 | Crawlability | 2 | N/A | Owner policy excludes independent docs sites. | — |
| F5 | Structured data | 2 | N/A | Owner policy excludes independent docs sites. | — |
| G1 | Published artifact | 3 | 0 | 0 public GitHub release records; source clone is the supported installation path. | Select and approve a supportable versioned artifact. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No independent registry listing matched under the canonical installation instructions. | Mirror public project details if a registry package is adopted. |
| G3 | Releases | 2 | 0 | 0 releases and 0 tags from GitHub. | Review an actual release milestone and notes. |
| G4 | Install parity | 2 | 0 | Source installation checked on Ubuntu; no independently published artifact was available for parity. | Verify the independent artifact after publication. |
| H1 | Own-network cross-links | 3 | 1.5 | The MT Stack guide links to the owner: True. Published return link: False. | Publish the MT Stack return and complementary owner links. |
| H2 | Directories and lists | 3 | 0 | Relevant competitor and directory search ran. External listings and submissions remain unverified. | Check listing eligibility before any external submission. |
| H3 | Canonical write-up | 2 | 1 | The published MT Stack guide describes and links to the project. | Approve a project walkthrough or pinned onboarding reference. |
| H4 | Profile surfaces | 2 | 0 | The GitHub profile pins four other repos; profile README returned HTTP 404. | Choose profile pins with the owner. |
| I1 | Activity | 2 | 2 | Published HEAD 55b681d 2026-11-19 Merge branch 'fix/linux_codex_claude_code_tts_announcements_standalone-stack'; pushedAt=2026-11-25T10:20:52Z. See checked origin graph below. | — |
| I2 | Release cadence | 1 | 0 | 0 release records; no verified stable milestone. | Decide whether to publish a stable milestone. |
| I3 | Triage | 1 | 1 | GitHub REST listed 0 open issues/PRs. | — |
| I4 | Entry point | 1 | 0 | GitHub GraphQL pinned issues: 0; discussions enabled: False. | Approve and publish a pinned installation reference. |

### Recent default-branch commit graph (I1 evidence)

The fetched origin/master and GitHub commits API both returned `55b681d292714958b8b6cb6390de99b7d7476694`.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   55b681d 2026-11-19 Merge branch 'fix/linux_codex_claude_code_tts_announcements_standalone-stack'
|\
| * 107c422 2026-11-19 fix: keep TTS component discovery side-effect free
|/
*   1141761 2026-11-18 merge: announce GPT-6.2 model names
|\
| * 4fd0c63 2026-11-18 feat: announce GPT-6.2 model names
|/
*   b31c3a0 2026-11-14 Merge docs: correct speech component default
|\
| * 801508f 2026-11-14 docs: correct speech component default
|/
*   8192335 2026-10-25 Merge verified installer documentation
|\
| * 6ef14b3 2026-10-25 docs: document installer lifecycle and standalone support
* | 7d6f8aa 2026-10-25 Merge verified standalone lifecycle support
|\|
| * aa13b19 2026-10-25 fix: refresh verified standalone selection support
* | 93bb554 2026-10-25 Merge validated standalone installer support
|\|
| * 17bed81 2026-10-25 fix: retain clean cancellation in standalone installer menus
```

### Verified local improvements

The prior About description was “Linux Codex/Claude Code TTS Announcements is a Linux TTS hook engine that speaks lifecycle updates for developers using coding agents.”. Previous topics were ai-agents, claude-code, codex, kokoro, text-to-speech, tts, agent-hooks, claude-code-hooks, codex-cli, linux, python, rust, voice-notifications. Previous homepage was empty. Source commit `6b77730` is on local `master`; score above uses only GitHub-served source and observed public metadata. The local Markdown rendered and includes the dynamic activity badge block and the Ubuntu-verified catalog query. Remaining local reference results: https://github.com/mikaeltorni/linux_codex_claude_code_tts_announcements/commits/master (inconclusive).

## Not applicable

| ID | Reason |
| --- | --- |
| F1 | Owner policy excludes independent docs sites. |
| F2 | Owner policy excludes independent docs sites. |
| F3 | Owner policy excludes independent docs sites. |
| F4 | Owner policy excludes independent docs sites. |
| F5 | Owner policy excludes independent docs sites. |
| E2 | Owner policy excludes community and contribution files. |
| E3 | Owner policy excludes community and contribution files. |
| E4 | Owner policy excludes community and contribution files. |
| D2 | Owner policy excludes llms.txt. |

## Penalties

| ID | Penalty | Points | Evidence |
| --- | --- | --- | --- |
| P6 | Unreachable public references | 2 | https://github.com/mikaeltorni/installation_scripts, https://github.com/mikaeltorni/installation_scripts/blob/master/DEPENDENCIES.md |

## Pending user actions

| Action | Why it needs the user | Exact command or draft |
| --- | --- | --- |
| Publish reviewed source docs | Approval is required to publish source changes. | `git -C /home/mk/projects/linux_codex_claude_code_tts_announcements push origin master` |
| Social preview | GitHub reports no custom image. | Settings → General → Social preview. Upload the verified 1280×640 local asset `docs/social-card.png`. |
| Versioned release or registry distribution | Requires choosing and supporting an artifact. | Review notes and confirm the distribution format before tagging and publishing. |
| Profile feature, directory submission or pinned quickstart | These are public account actions. | Draft title: Linux Codex/Claude Code TTS Announcements is a Linux TTS hook engine that speaks lifecycle updates for developers using coding agents. |

## Round history

| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-10-21 | 29.1/100 | Registered the explicitly requested private repo and measured its published `master` baseline. |
| 2 | 2026-10-21 | 37.2/100 | Replaced the empty About text with a 133-character Linux TTS hook definition and added seven relevant topics; repository remains private. |
| 3 | 2026-10-21 | 37.2/100 | Re-audited every criterion and the published graph; improved the target README/Cargo metadata/card and the private dependency map locally. The score stays tied to GitHub's unchanged content until the owner publishes both branches. |
| 4 | 2026-11-25 | 51.9/100 | Measured public baseline at 55b681d after the MT Stack release. |
| 5 | 2026-11-25 | 53.1/100 | Applied GitHub metadata and verified local documentation at 6b77730; GitHub source measured at 55b681d. |
