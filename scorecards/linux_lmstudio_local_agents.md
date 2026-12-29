# SEO Scorecard — linux_lmstudio_local_agents

- Canonical URL: <https://github.com/mikaeltorni/linux_lmstudio_local_agents>
- Round: 3   Date: 2026-12-08   Score: 64.2/100 (52/81 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `6c7961419c6d33ab9b175aebc855bb5a3213f77f` on 2026-12-29. Public repository ID `R_kgDOTApu4g`.
- The score and penalties reflect the dated round above. The 2026-12-29 publication check updates B3 and I1 evidence only.

## Keyword model

| Role | Terms | Why |
| --- | --- | --- |
| Primary | LM Studio server installer | Describes the installer or runtime that exists today. |
| Secondary | GGUF, systemd user service, OpenAI-compatible local server, local inference, LM Studio CLI | Reflects the public README and component interface. |
| Long-tail | run LM Studio headless on Ubuntu; autostart a GGUF model; switch models from a shell; start a local OpenAI-compatible server; configure a systemd user service | Specific tasks users can search for. |
| Confusable with | The official LM Studio download and Ollama | Public web queries revealed related alternatives. Combined exact-slug searches returned no results on 2026-11-25. This observation is limited to the queries tested. |

## Criteria

| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | Current About and published README share this definition: Linux LM Studio Local Agents is an LM Studio server installer that runs a local OpenAI-compatible service and manages GGUF model selection for Ubuntu developers. | — |
| A2 | Topics | 4 | 4 | GitHub lists 13 relevant topics: ai-agents, gguf, linux, llmster, lm-studio, local-inference, local-llm, model-management, model-serving, openai-compatible, rust, systemd, ubuntu. | — |
| A3 | Homepage URL | 2 | 1 | The GitHub About homepage points to a verified [start section](https://github.com/mikaeltorni/linux_lmstudio_local_agents#inspect-the-installer-components). | A standalone canonical distribution would meet the broader criterion. |
| A4 | Name fit | 3 | 1.5 | The GitHub slug and physical directory are both `linux_lmstudio_local_agents`. The opening identifies LM Studio server installer and GGUF model selection. | — |
| A5 | Social preview | 3 | 1.5 | The published `docs/component-catalog.png` measures 1280 × 640. GitHub has no custom preview. | Set the reviewed card. |
| B1 | H1 | 3 | 3 | The rendered opening has one H1, Linux LM Studio Local Agents — LM Studio server installer. | — |
| B2 | Value proposition | 3 | 3 | The opening describes LM Studio server installer and GGUF model selection. | — |
| B3 | Badges | 2 | 1 | Scored round — All three badge images loaded. Graph and issue destinations returned 200. The browser history URL returned 429 and the branch API returned its exact SHA. Shields reported yesterday, 52/month and zero issues. Update on 2026-12-29 — At `6c79614`, the README opening has Last commit, Commit activity and Issues. All three images and their three GitHub destinations returned HTTP 200. | — |
| B4 | Visual proof | 3 | 3 | The opening embeds the published `docs/component-catalog.png` with descriptive alt text. The asset returned 200. | — |
| B5 | Instant start | 2 | 2 | The published opening has a clone-to-catalog route. The public clone listed `models`. | — |
| B6 | Navigation | 2 | 2 | The opening offers navigation and all 2 internal anchors resolve. | — |
| C1 | Required sections | 3 | 3 | The public guide covers model switching, repository dependencies, standalone installation, component defaults and model lifecycle. | — |
| C2 | Heading semantics | 3 | 1.5 | The guide uses one top-level title and nested documentation sections. Some section names remain generic. | Use descriptive headings when editing those sections. |
| C3 | Keyword coverage | 3 | 3 | The title, opening and usage content describe LM Studio server installer and GGUF model selection. | — |
| C4 | Runnable examples | 2 | 1 | The README has 4 language-tagged fences. The catalog query passed from a fresh public clone. | Authenticated, GUI and modifying forms were outside this link and catalog audit. |
| C5 | Accessible references | 2 | 1 | 16 of 17 fetched URLs returned 200. All 2 internal anchors work. The commits browser URL returned 429. The exact branch API returned 200. | Recheck the web destination with a fresh quota. |
| C6 | Positioning | 2 | 2 | The README identifies the Ubuntu systemd user service and LM Studio lms integration. | — |
| D1 | Question-shaped FAQ | 3 | 3 | The published README contains 5 concrete question headings. | — |
| D2 | `llms.txt` | 2 | N/A | Owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 2 | The exact About definition appears in the published README. | — |
| D4 | Disambiguation | 2 | 2 | Published metadata and README identify LM Studio server installer and GGUF model selection. | — |
| D5 | Machine-readable metadata | 1 | 0 | No complete canonical project-level citation or manifest metadata was verified. | Add or align project-level machine-readable metadata. |
| E1 | License | 3 | 3 | GitHub identifies MIT and the published tree contains `LICENSE.md`. | — |
| E2 | Community files | 2 | N/A | Owner policy excludes community and contribution files. | — |
| E3 | Templates | 2 | N/A | Owner policy excludes community and contribution files. | — |
| E4 | Community Standards | 3 | N/A | Owner policy excludes community and contribution files. | — |
| F1 | Published site | 2 | N/A | Owner policy excludes independent docs sites. | — |
| F2 | Titles and descriptions | 2 | N/A | Owner policy excludes independent docs sites. | — |
| F3 | Share cards | 2 | N/A | Owner policy excludes independent docs sites. | — |
| F4 | Crawlability | 2 | N/A | Owner policy excludes independent docs sites. | — |
| F5 | Structured data | 2 | N/A | Owner policy excludes independent docs sites. | — |
| G1 | Published artifact | 3 | 0 | GitHub reports zero releases and no independently published project artifact was established. | Evaluate a supported artifact. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No project distribution metadata was verified for comparison. | Verify parity if an artifact is published. |
| G3 | Releases | 2 | 0 | GitHub reports zero releases and zero tags. | Document notes with a supported release. |
| G4 | Install parity | 2 | 0 | The source catalog passed. No separately distributed artifact was verified for installation parity. | Verify parity on an approved release. |
| H1 | Own-network cross-links | 3 | 1.5 | The published MT Stack guide and Linux Programming Setup link back. The LM Studio guide links to both. | Use verified published cross-links. |
| H2 | Directories and lists | 3 | 0 | Exact-name searches did not establish a qualifying independent list. GitHub topic pages and generic mirrors are not independent listings. | Check listing eligibility before drafting a submission. |
| H3 | Canonical write-up | 2 | 1 | The published MT Stack project table describes LM Studio model serving and selection. | Assess a dedicated guide if needed. |
| H4 | Profile surfaces | 2 | 0 | The project is absent from the four public profile pins and the profile README endpoint returned 404. | Profile placement requires owner approval. |
| I1 | Activity | 2 | 2 | Published HEAD 6c79614 2026-12-29 Merge branch 'docs/linux_lmstudio_local_agents_installer-performance' matches origin/master. GitHub pushedAt=2026-12-29T13:22:19Z. See the graph below. | — |
| I2 | Release cadence | 1 | 0 | GitHub lists zero releases and no independent release cadence was established. | Revisit at a supported release. |
| I3 | Triage | 1 | 1 | Issues are enabled. GitHub reports zero open issues or pull requests. | — |
| I4 | Entry point | 1 | 0 | GitHub reports zero pinned issues and zero discussions. Discussions are disabled. | A pinned entry requires approval. |

### Recent default-branch commit graph (I1 evidence)

On 2026-12-29, GitHub’s commits API and the fetched `origin/master` agreed on `6c7961419c6d33ab9b175aebc855bb5a3213f77f`.
The published tree includes a root `CITATION.cff`. The README links to MT Stack.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   6c79614 2026-12-29 Merge branch 'docs/linux_lmstudio_local_agents_installer-performance'
|\
| * ee2d79f 2026-12-29 docs(linux_lmstudio_local_agents): guide efficient installer updates
|/
*   1ddf5f6 2026-12-25 Merge branch 'feat/linux_lmstudio_local_agents_qwen4-default-model' (docs)
|\
| * 5c25309 2026-12-25 docs: document Qwen4-35B-A3B 128K profile, runtime 2.89.0, and llmster 0.1.6-1
|/
*   f607838 2026-12-25 Merge branch 'feat/linux_lmstudio_local_agents_qwen4-default-model'
|\
| * d006fb9 2026-12-25 feat(models): default to uncensored Qwen4-35B-A3B Heretic v3 at 128K on RTX 4090
|/
*   35fd844 2026-12-25 Merge branch 'feat/linux_lmstudio_local_agents_runtime-and-multishard' (sha256 fix)
|\
| * 7937975 2026-12-25 fix(daemon): record full sha256 pin for llmster 0.1.6-1 installer
* | 26e05d9 2026-12-25 Merge branch 'feat/linux_lmstudio_local_agents_runtime-and-multishard'
|\|
| * e234c10 2026-12-25 feat(download): pin llmster 0.1.6-1 and support multi-shard GGUF downloads
|/
*   df11918 2026-12-25 Merge branch 'chore/linux_lmstudio_local_agents_refresh-installer-support'
|\
| * a078f87 2026-12-25 chore(installer): refresh shared installer support
|/
```

### Verified local improvements

The prior About description was “(empty)”. Previous topics were ai-agents, gguf, lm-studio, local-llm, openai-compatible. Previous homepage was empty. Source commit `5b7c387` is on local `master`; score above uses only GitHub-served source and observed public metadata. The local Markdown rendered and includes the dynamic activity badge block and the Ubuntu-verified catalog query. Remaining local reference results: https://github.com/mikaeltorni/linux_lmstudio_local_agents/commits/master (inconclusive).

### Local citation and publication review

Local citation commit `9eadee3` passed the CFF 1.2.0 schema check. Its
description and canonical URL match GitHub, its keywords are existing project
topics, and its license matches the published MIT license. The isolated review
branch `docs/linux_lmstudio_local_agents_seo-publication` at `bc61e86` changes only `CITATION.cff`
relative to the exact published head. The published score still reflects the
GitHub branch.

### Python topic follow-up

The [published README](https://github.com/mikaeltorni/linux_lmstudio_local_agents/blob/6b19faff0819677defdb69f8a5776f39c4f4e51f/README.md)
documents the Python menu and model selector alongside the Rust implementation. GitHub readback confirmed the additional `python` topic and all
previous topics. The scored round retains its originally measured evidence.

### Headless serving topic

The [published README](https://github.com/mikaeltorni/linux_lmstudio_local_agents/blob/6b19faff0819677defdb69f8a5776f39c4f4e51f/README.md)
documents serving local models through the headless LM Studio service without
the desktop application. GitHub confirmed the added `headless` topic
alongside the existing topics, and owner-scoped search returned the project.
The scored round retains its original evidence.

### AppImage topic verification (2026-12-08)

The [published README](https://github.com/mikaeltorni/linux_lmstudio_local_agents/blob/6b19faff0819677defdb69f8a5776f39c4f4e51f/README.md) documents installation of the LM Studio AppImage alongside the headless runtime bundle. GitHub lists `appimage` alongside all 16 previous topics. GitHub search also returns this project for the `topic:appimage` filter.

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
| None | None | 0 | All measured destinations resolved or had corroborating branch API evidence. There was no confirmed SEO penalty. |

## Pending user actions

| Action | Why it needs the user | Exact command or draft |
| --- | --- | --- |
| Social preview | GitHub reports no custom image. | Settings → General → Social preview. Upload the verified 1280×640 published asset `docs/component-catalog.png`. |
| Versioned release or registry distribution | Requires choosing and supporting an artifact. | Review notes and confirm the distribution format before tagging and publishing. |
| Profile feature, directory submission or pinned quickstart | These are public account actions. | Draft title: Linux LM Studio Local Agents is an LM Studio server installer that runs a local OpenAI-compatible service and manages GGUF model selection for Ubuntu developers. |

## Round history

| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-11-25 | 19.8/100 | Measured public baseline at 81fedf2 after the MT Stack release. |
| 2 | 2026-11-25 | 25.3/100 | Applied GitHub metadata and verified local documentation at 5b7c387; GitHub source measured at 81fedf2. |
| 3 | 2026-12-08 | 64.2/100 | Verified the published graph, catalog, README links and repository health. Set and verified the GitHub About start link and two relevant topics. |
