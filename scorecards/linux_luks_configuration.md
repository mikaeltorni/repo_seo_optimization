# SEO Scorecard — linux_luks_configuration

- Canonical URL: <https://github.com/mikaeltorni/linux_luks_configuration>
- Round: 3   Date: 2026-12-08   Score: 64.2/100 (52/81 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `b1f632c908e6a213967b001d0326dd3858f5a9ec` on 2026-12-29. Public repository ID `R_kgDOTIZmKw`.
- The score and penalties reflect the dated round above. The 2026-12-29 publication check updates B3 and I1 evidence only.

## Keyword model

| Role | Terms | Why |
| --- | --- | --- |
| Primary | LUKS provisioning installer | Describes the installer or runtime that exists today. |
| Secondary | cryptsetup, disk encryption, Ubuntu, block devices, encrypted volumes | Reflects the public README and component interface. |
| Long-tail | list LUKS installer components; confirm the exact LUKS device; test LUKS in a disposable VM; install cryptsetup tools; preserve encrypted data when reconfiguring | Specific tasks users can search for. |
| Confusable with | Ubuntu guided full-disk encryption and cryptsetup itself | Public web queries revealed related alternatives. Combined exact-slug searches returned no results on 2026-11-25. This observation is limited to the queries tested. |

## Criteria

| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | Current About and published README share this definition: Linux LUKS Configuration is a LUKS provisioning installer that provides opt-in encryption tools and explicit device confirmation for Ubuntu administrators. | — |
| A2 | Topics | 4 | 4 | GitHub lists 11 relevant topics: bash, block-devices, cryptsetup, data-at-rest, disk-encryption, encrypted-volumes, linux, linux-administration, luks, ubuntu, volume-provisioning. | — |
| A3 | Homepage URL | 2 | 1 | The GitHub About homepage points to a verified [start section](https://github.com/mikaeltorni/linux_luks_configuration#inspect-the-installer-components). | A standalone canonical distribution would meet the broader criterion. |
| A4 | Name fit | 3 | 1.5 | The GitHub slug and physical directory are both `linux_luks_configuration`. The opening identifies opt-in LUKS tools and explicitly confirmed volume provisioning. | — |
| A5 | Social preview | 3 | 1.5 | The published `docs/component-catalog.png` measures 1280 × 640. GitHub has no custom preview. | Set the reviewed card. |
| B1 | H1 | 3 | 3 | The rendered opening has one H1, Linux LUKS Configuration — LUKS provisioning installer. | — |
| B2 | Value proposition | 3 | 3 | The opening describes opt-in LUKS tools and explicitly confirmed volume provisioning. | — |
| B3 | Badges | 2 | 1 | Scored round — All three badge images loaded. Graph and issue destinations returned 200. The browser history URL returned 429 and the branch API returned its exact SHA. Shields reported yesterday, 12/month and zero issues. Update on 2026-12-29 — At `b1f632c`, the README opening has Last commit, Commit activity and Issues. All three images and their three GitHub destinations returned HTTP 200. | — |
| B4 | Visual proof | 3 | 3 | The opening embeds the published `docs/component-catalog.png` with descriptive alt text. The asset returned 200. | — |
| B5 | Instant start | 2 | 2 | The published opening has a clone-to-catalog route. The public clone listed `cryptsetup_tools`. | — |
| B6 | Navigation | 2 | 2 | The opening offers navigation and all 2 internal anchors resolve. | — |
| C1 | Required sections | 3 | 3 | The public guide covers the opt-in safety model, device confirmation, disposable VM examples and uninstall behavior. | — |
| C2 | Heading semantics | 3 | 1.5 | The guide uses one top-level title and nested documentation sections. Some section names remain generic. | Use descriptive headings when editing those sections. |
| C3 | Keyword coverage | 3 | 3 | The title, opening and usage content describe opt-in LUKS tools and explicitly confirmed volume provisioning. | — |
| C4 | Runnable examples | 2 | 1 | The README has 2 language-tagged fences. The catalog query passed from a fresh public clone. | Authenticated, GUI and modifying forms were outside this link and catalog audit. |
| C5 | Accessible references | 2 | 1 | 9 of 10 fetched URLs returned 200. All 2 internal anchors work. The commits browser URL returned 429. The exact branch API returned 200. | Recheck the web destination with a fresh quota. |
| C6 | Positioning | 2 | 2 | The guide distinguishes installing the tools from provisioning a volume and documents the default-off choices. | — |
| D1 | Question-shaped FAQ | 3 | 3 | The published README contains 5 concrete question headings. | — |
| D2 | `llms.txt` | 2 | N/A | Owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 2 | The exact About definition appears in the published README. | — |
| D4 | Disambiguation | 2 | 2 | Published metadata and README identify opt-in LUKS tools and explicitly confirmed volume provisioning. | — |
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
| H1 | Own-network cross-links | 3 | 1.5 | Verified reciprocal public README links with the MT Stack guide. | Use verified published cross-links. |
| H2 | Directories and lists | 3 | 0 | Exact-name searches did not establish a qualifying independent list. GitHub topic pages and generic mirrors are not independent listings. | Check listing eligibility before drafting a submission. |
| H3 | Canonical write-up | 2 | 1 | The MT Stack guide describes the provisioning component and links to its device checks. | Assess a dedicated guide if needed. |
| H4 | Profile surfaces | 2 | 0 | The project is absent from the four public profile pins and the profile README endpoint returned 404. | Profile placement requires owner approval. |
| I1 | Activity | 2 | 2 | Published HEAD b1f632c 2026-12-29 Merge branch 'docs/linux_luks_configuration_installer-performance' matches origin/master. GitHub pushedAt=2026-12-29T13:22:18Z. See the graph below. | — |
| I2 | Release cadence | 1 | 0 | GitHub lists zero releases and no independent release cadence was established. | Revisit at a supported release. |
| I3 | Triage | 1 | 1 | Issues are enabled. GitHub reports zero open issues or pull requests. | — |
| I4 | Entry point | 1 | 0 | GitHub reports zero pinned issues and zero discussions. Discussions are disabled. | A pinned entry requires approval. |

### Recent default-branch commit graph (I1 evidence)

On 2026-12-29, GitHub’s commits API and the fetched `origin/master` agreed on `b1f632c908e6a213967b001d0326dd3858f5a9ec`.
The published tree includes a root `CITATION.cff`. The README links to MT Stack.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   b1f632c 2026-12-29 Merge branch 'docs/linux_luks_configuration_installer-performance'
|\
| * b9fa94a 2026-12-29 docs(linux_luks_configuration): guide efficient installer updates
|/
*   bf7c8f3 2026-12-25 Merge branch 'chore/linux_luks_configuration_refresh-installer-support'
|\
| * 45060c2 2026-12-25 chore(installer): refresh shared installer support
|/
*   875714a 2026-12-25 Merge branch 'refactor/linux_luks_configuration_rust-overhaul'
|\
| * 1c742bf 2026-12-25 test: recognise the LUKS checkout by its Rust source
| * 757063e 2026-12-25 fix: keep crypttab and fstab records of similarly named mappings
| * 947ee03 2026-12-25 fix: protect the disk behind a Btrfs subvolume root
| * 404fa6d 2026-12-25 refactor: move LUKS provisioning and prompts from Bash to Rust
| * e06c294 2026-12-25 fix: keep missing LUKS format consent missing in --collect-config
|/
*   aaee0bc 2026-12-24 Merge branch 'docs/linux_luks_configuration_complete-setup-docs'
|\
| * 3dc578a 2026-12-24 docs: cover restarts, header backups, temporary files and logs
|/
```

### Verified local improvements

The prior About description was “(empty)”. Previous topics were empty. Previous homepage was empty. Source commit `3e28315` is on local `master`; score above uses only GitHub-served source and observed public metadata. The local Markdown rendered and includes the dynamic activity badge block and the Ubuntu-verified catalog query. Remaining local reference results: https://github.com/mikaeltorni/linux_luks_configuration/commits/master (inconclusive).

### Local citation and publication review

Local citation commit `9f718b5` passed the CFF 1.2.0 schema check. Its
description and canonical URL match GitHub, its keywords are existing project
topics, and its license matches the published MIT license. The isolated review
branch `docs/linux_luks_configuration_seo-publication` at `36c45f3` changes only `CITATION.cff`
relative to the exact published head. The published score still reflects the
GitHub branch.

### GitHub feature topics

The [published README](https://github.com/mikaeltorni/linux_luks_configuration/blob/968d9b670e0facbc842c29d9cc82da2204b83a9c/README.md)
documents LUKS2 volumes and persistent crypttab entries. GitHub readback confirmed `luks2`, `crypttab` alongside
the existing topics. The scored round retains its originally measured evidence.

### fstab topic verification (2026-12-08)

The [published README](https://github.com/mikaeltorni/linux_luks_configuration/blob/968d9b670e0facbc842c29d9cc82da2204b83a9c/README.md) documents how volume provisioning records tagged entries in `/etc/fstab` and `/etc/crypttab`. GitHub lists `fstab` alongside all 14 previous topics and returns the repository for the `topic:fstab` filter.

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
| Profile feature, directory submission or pinned quickstart | These are public account actions. | Draft title: Linux LUKS Configuration is a LUKS provisioning installer that provides opt-in encryption tools and explicit device confirmation for Ubuntu administrators. |

## Round history

| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-11-25 | 27.2/100 | Measured public baseline at b9c6920 after the MT Stack release. |
| 2 | 2026-11-25 | 36.4/100 | Applied GitHub metadata and verified local documentation at 3e28315; GitHub source measured at b9c6920. |
| 3 | 2026-12-08 | 64.2/100 | Verified the published graph, catalog, README links and repository health. Set and verified the GitHub About start link and two relevant topics. |
