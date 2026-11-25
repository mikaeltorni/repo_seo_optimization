# SEO Scorecard — linux_lmstudio_local_agents

- Canonical URL: <https://github.com/mikaeltorni/linux_lmstudio_local_agents>
- Round: 1   Date: 2026-11-25   Score: 19.8/100 (18/81 raw, 2 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `81fedf24f263f84c2cf7e9b639a823d0cae39c2d`. Immutable GitHub ID `R_kgDOTApu4g`.

## Keyword model

| Role | Terms | Why |
| --- | --- | --- |
| Primary | LM Studio server installer | Describes the installer or runtime that exists today. |
| Secondary | GGUF, systemd user service, OpenAI-compatible local server, local inference, LM Studio CLI | Reflects the public README and component interface. |
| Long-tail | run LM Studio headless on Ubuntu; autostart a GGUF model; switch models from a shell; start a local OpenAI-compatible server; configure a systemd user service | Specific tasks users can search for. |
| Confusable with | The official LM Studio download and Ollama | Public web queries revealed related alternatives. Combined exact-slug searches returned no results on 2026-11-25. This observation is limited to the queries tested. |

## Criteria

| ID | Criterion | Max | Score | Evidence |
| --- | --- | --- | --- | --- |
| A1 | About description | 3 | 0 | GitHub About: empty; exact published README match: False. |
| A2 | Topics | 4 | 2 | GitHub topics (5): ai-agents, gguf, lm-studio, local-llm, openai-compatible. |
| A3 | Homepage URL | 2 | 0 | GitHub homepage: empty; HTTP status unmeasured. GitHub README section serves as the start point. |
| A4 | Name fit | 3 | 1.5 | Published slug `linux_lmstudio_local_agents`; public entrypoint uses install.sh or a separate executable name. |
| A5 | Social preview | 3 | 0 | GraphQL usesCustomOpenGraphImage=False. |
| B1 | H1 | 3 | 1.5 | Published H1: Linux LM Studio Local Agents. |
| B2 | Value proposition | 3 | 0 | Published README definition and About exact match: False. |
| B3 | Badges | 2 | 0 | 0 badge images found: none. Activity snapshot badges can go stale. |
| B4 | Visual proof | 3 | 0 | Published visual in first 40 lines: none. |
| B5 | Instant start | 2 | 0 | Read the published opening and Ubuntu VM release checks. The full clone and catalog quickstart is only credited from published docs. |
| B6 | Navigation | 2 | 0 | 256 README lines with 0 early anchor links. |
| C1 | Required sections | 3 | 1.5 | Published sections include Model switching model, Repository dependencies, Install, Components, Tooling, Detect, reconfigure, and uninstall, Disclaimer, Installer lifecycle. |
| C2 | Heading semantics | 3 | 1.5 | 1 H1 with first heading levels h1, h2, h2, h2, h2, h2, h2, h2, h2. |
| C3 | Keyword coverage | 3 | 0 | Primary phrase LM Studio server installer; exact definition and heading coverage checked separately. |
| C4 | Runnable examples | 2 | 1 | 3/3 fences are language-tagged. The Ubuntu VM checked the component query. |
| C5 | Accessible references | 2 | 1 | 10 rendered references; broken or private: https://github.com/mikaeltorni/agent_command_center, https://github.com/mikaeltorni/installation_scripts, https://github.com/mikaeltorni/installation_scripts/blob/master/DEPENDENCIES.md; inconclusive: none. |
| C6 | Positioning | 2 | 0 | Published scope, setup prerequisites and audience reviewed. |
| D1 | Question-shaped FAQ | 3 | 0 | 0 question headings in published README. |
| D2 | `llms.txt` | 2 | N/A | Owner policy excludes llms.txt. |
| D3 | Definitional sentence | 2 | 0 | Full About sentence present in published README: False. |
| D4 | Disambiguation | 2 | 1 | Compared against The official LM Studio download and Ollama; publisher, purpose and platform were reviewed. |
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
| I1 | Activity | 2 | 2 | Published HEAD 81fedf2 2026-11-25 fix: use the user's Cargo cache for LM Studio builds; pushedAt=2026-11-25T14:20:19Z. See checked origin graph below. |
| I2 | Release cadence | 1 | 0 | 0 release records; no verified stable milestone. |
| I3 | Triage | 1 | 1 | GitHub REST listed 0 open issues/PRs. |
| I4 | Entry point | 1 | 0 | GitHub GraphQL pinned issues: 0; discussions enabled: False. |

### Recent default-branch commit graph (I1 evidence)

The fetched origin/master and GitHub commits API both returned `81fedf24f263f84c2cf7e9b639a823d0cae39c2d`.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
* 81fedf2 2026-11-25 fix: use the user's Cargo cache for LM Studio builds
*   1a16cc7 2026-11-14 Merge LM Studio documentation cleanup
|\
| * cc14801 2026-11-14 docs: correct LM Studio runtime ownership
* | d7eacee 2026-11-14 Merge LM Studio documentation cleanup
|\|
| * cd0f5fd 2026-11-14 docs: correct LM Studio component examples
* | dde61b9 2026-11-14 Merge obsolete serving selection cleanup
|\|
| * 283b875 2026-11-14 chore: remove obsolete serving selection
|/
*   c3a8cc4 2026-10-25 Merge verified installer documentation
|\
| * 3088741 2026-10-25 docs: document installer lifecycle and standalone support
* | 586efbb 2026-10-25 Merge verified standalone lifecycle support
|\|
| * d4a3999 2026-10-25 fix: refresh verified standalone selection support
* | 1625d26 2026-10-25 Merge validated standalone installer support
|\|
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
| Publish reviewed source docs | Approval is required to publish source changes. | `git -C /home/mk/projects/linux_lmstudio_local_agents push origin master` |
| Social preview | GitHub reports no custom image. | Settings → General → Social preview. Use a measured 1280×640 screenshot or diagram. |
| Versioned release or registry distribution | Requires choosing and supporting an artifact. | Review notes and confirm the distribution format before tagging and publishing. |
| Profile feature, directory submission or pinned quickstart | These are public account actions. | Draft title: Linux LM Studio Local Agents is an LM Studio server installer that runs a local OpenAI-compatible service and manages GGUF model selection for Ubuntu developers. |

## Round history

| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-11-25 | 19.8/100 | Measured public baseline at 81fedf2 after the MT Stack release. |
