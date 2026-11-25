# SEO Scorecard — linux_kitty_terminal_description

- Canonical URL: <https://github.com/mikaeltorni/linux_kitty_terminal_description>
- Round: 1   Date: 2026-11-25   Score: 21.6/100 (19.5/81 raw, 2 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `ba1fdc211ca01147ff16e9f08cad8123ec75a99e`. Immutable GitHub ID `R_kgDOS_hlpQ`.

## Keyword model

| Role | Terms | Why |
| --- | --- | --- |
| Primary | Kitty tab title generator | Describes the installer or runtime that exists today. |
| Secondary | Kitty terminal, OpenRouter, Codex CLI, Claude Code hooks, Git context | Reflects the public README and component interface. |
| Long-tail | set Kitty tab titles from Claude Code prompts; summarize Codex prompts with OpenRouter; fall back to a raw prompt; show a Git branch in the tab title; generate conventional commit subjects | Specific tasks users can search for. |
| Confusable with | Static Kitty title hooks and generic summarizers | Public web queries revealed related alternatives. Combined exact-slug searches returned no results on 2026-11-25. This observation is limited to the queries tested. |

## Criteria

| ID | Criterion | Max | Score | Evidence |
| --- | --- | --- | --- | --- |
| A1 | About description | 3 | 0 | GitHub About: empty; exact published README match: False. |
| A2 | Topics | 4 | 2 | GitHub topics (5): kitty, llm, openrouter, python, terminal. |
| A3 | Homepage URL | 2 | 0 | GitHub homepage: empty; HTTP status unmeasured. GitHub README section serves as the start point. |
| A4 | Name fit | 3 | 1.5 | Published slug `linux_kitty_terminal_description`; public entrypoint uses install.sh or a separate executable name. |
| A5 | Social preview | 3 | 0 | GraphQL usesCustomOpenGraphImage=False. |
| B1 | H1 | 3 | 1.5 | Published H1: Linux Kitty Terminal Description. |
| B2 | Value proposition | 3 | 1.5 | Published README definition and About exact match: False. |
| B3 | Badges | 2 | 0 | 0 badge images found: none. Activity snapshot badges can go stale. |
| B4 | Visual proof | 3 | 0 | Published visual in first 40 lines: none. |
| B5 | Instant start | 2 | 0 | Read the published opening and Ubuntu VM release checks. The full clone and catalog quickstart is only credited from published docs. |
| B6 | Navigation | 2 | 0 | 245 README lines with 0 early anchor links. |
| C1 | Required sections | 3 | 1.5 | Published sections include Repository dependencies, Install, Usage, Development, Component selection, Detect, reconfigure, and uninstall, Disclaimer, Installer lifecycle. |
| C2 | Heading semantics | 3 | 1.5 | 1 H1 with first heading levels h1, h2, h2, h2, h2, h2, h2, h2, h2. |
| C3 | Keyword coverage | 3 | 0 | Primary phrase Kitty tab title generator; exact definition and heading coverage checked separately. |
| C4 | Runnable examples | 2 | 1 | 6/6 fences are language-tagged. The Ubuntu VM checked the component query. |
| C5 | Accessible references | 2 | 1 | 5 rendered references; broken or private: https://github.com/mikaeltorni/agent_command_center, https://github.com/mikaeltorni/installation_scripts, https://github.com/mikaeltorni/installation_scripts/blob/master/DEPENDENCIES.md; inconclusive: none. |
| C6 | Positioning | 2 | 0 | Published scope, setup prerequisites and audience reviewed. |
| D1 | Question-shaped FAQ | 3 | 0 | 0 question headings in published README. |
| D2 | `llms.txt` | 2 | N/A | Owner policy excludes llms.txt. |
| D3 | Definitional sentence | 2 | 0 | Full About sentence present in published README: False. |
| D4 | Disambiguation | 2 | 1 | Compared against Static Kitty title hooks and generic summarizers; publisher, purpose and platform were reviewed. |
| D5 | Machine-readable metadata | 1 | 0 | Published package description and keywords exact and in scope: False. |
| E1 | License | 3 | 1.5 | GitHub identified MIT License. Root LICENSE.md and DISCLAIMER.md present: True. |
| E2 | Community files | 2 | N/A | Owner policy excludes community and contribution files. |
| E3 | Templates | 2 | N/A | Owner policy excludes community and contribution files. |
| E4 | Community Standards | 3 | N/A | Owner policy excludes community and contribution files. |
| F1 | Published site | 2 | N/A | Owner policy excludes independent docs sites. |
| F2 | Titles and descriptions | 2 | N/A | Owner policy excludes independent docs sites. |
| F3 | Share cards | 2 | N/A | Owner policy excludes independent docs sites. |
| F4 | Crawlability | 2 | N/A | Owner policy excludes independent docs sites. |
| F5 | Structured data | 2 | N/A | Owner policy excludes independent docs sites. |
| G1 | Published artifact | 3 | 0 | 0 public GitHub release records; source clone is the supported installation path. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No independent registry listing matched under the canonical installation instructions. |
| G3 | Releases | 2 | 0 | 0 releases and 0 tags from GitHub. |
| G4 | Install parity | 2 | 0 | Source installation checked on Ubuntu; no independently published artifact was available for parity. |
| H1 | Own-network cross-links | 3 | 1.5 | The MT Stack guide links to the owner: True. Published return link: False. |
| H2 | Directories and lists | 3 | 0 | Relevant competitor and directory search ran. External listings and submissions remain unverified. |
| H3 | Canonical write-up | 2 | 1 | The published MT Stack guide describes and links to the project. |
| H4 | Profile surfaces | 2 | 0 | The GitHub profile pins four other repos; profile README returned HTTP 404. |
| I1 | Activity | 2 | 2 | Published HEAD ba1fdc2 2026-11-18 Merge branch 'fix/linux_kitty_terminal_description_title-rate-limit-fallback'; pushedAt=2026-11-25T10:14:56Z. See checked origin graph below. |
| I2 | Release cadence | 1 | 0 | 0 release records; no verified stable milestone. |
| I3 | Triage | 1 | 1 | GitHub REST listed 0 open issues/PRs. |
| I4 | Entry point | 1 | 0 | GitHub GraphQL pinned issues: 0; discussions enabled: False. |

### Recent default-branch commit graph (I1 evidence)

The fetched origin/master and GitHub commits API both returned `ba1fdc211ca01147ff16e9f08cad8123ec75a99e`.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   ba1fdc2 2026-11-18 Merge branch 'fix/linux_kitty_terminal_description_title-rate-limit-fallback'
|\
| * 01b4daa 2026-11-18 docs: explain title model fallback routing
* | eb3cd62 2026-11-18 Merge branch 'fix/linux_kitty_terminal_description_title-rate-limit-fallback'
|\|
| * 1f4539e 2026-11-18 fix: fail over rate-limited title summaries
|/
*   c5b7845 2026-11-14 Merge Kitty helper cleanup
|\
| * adaed18 2026-11-14 chore: remove unused stdout flush helper
|/
*   9bf37af 2026-10-25 Merge verified installer documentation
|\
| * 5525e95 2026-10-25 docs: document installer lifecycle and standalone support
* | 870f786 2026-10-25 Merge verified standalone lifecycle support
|\|
| * 98193b1 2026-10-25 fix: refresh verified standalone selection support
* | 5a2bf91 2026-10-25 Merge validated standalone installer support
|\|
| * a180022 2026-10-25 fix: retain clean cancellation in standalone installer menus
```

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
| P6 | Unreachable public references | 2 | https://github.com/mikaeltorni/agent_command_center, https://github.com/mikaeltorni/installation_scripts, https://github.com/mikaeltorni/installation_scripts/blob/master/DEPENDENCIES.md |

## Pending user actions

| Action | Why it needs the user | Exact command or draft |
| --- | --- | --- |
| Publish reviewed source docs | Approval is required to publish source changes. | `git -C /home/mk/projects/linux_kitty_terminal_description push origin master` |
| Social preview | GitHub reports no custom image. | Settings → General → Social preview. Use a measured 1280×640 screenshot or diagram. |
| Versioned release or registry distribution | Requires choosing and supporting an artifact. | Review notes and confirm the distribution format before tagging and publishing. |
| Profile feature, directory submission or pinned quickstart | These are public account actions. | Draft title: Linux Kitty Terminal Description is a Kitty tab title generator that summarizes Codex and Claude Code prompts and includes project and Git context. |

## Round history

| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-11-25 | 21.6/100 | Measured public baseline at ba1fdc2 after the MT Stack release. |
