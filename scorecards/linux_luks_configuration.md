# SEO Scorecard — linux_luks_configuration

- Canonical URL: <https://github.com/mikaeltorni/linux_luks_configuration>
- Round: 2   Date: 2026-11-25   Score: 36.4/100 (29.5/81 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `b9c6920c20ae00ae6ba9ed39eeef05d2ecca0c57`. Immutable GitHub ID `R_kgDOTIZmKw`.

## Keyword model

| Role | Terms | Why |
| --- | --- | --- |
| Primary | LUKS provisioning installer | Describes the installer or runtime that exists today. |
| Secondary | cryptsetup, disk encryption, Ubuntu, block devices, encrypted volumes | Reflects the public README and component interface. |
| Long-tail | list LUKS installer components; confirm the exact LUKS device; test LUKS in a disposable VM; install cryptsetup tools; preserve encrypted data when reconfiguring | Specific tasks users can search for. |
| Confusable with | Ubuntu guided full-disk encryption and cryptsetup itself | Public web queries revealed related alternatives. Combined exact-slug searches returned no results on 2026-11-25. This observation is limited to the queries tested. |

## Criteria

| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | --- | --- | --- | --- |
| A1 | About description | 3 | 1.5 | GitHub About: Linux LUKS Configuration is a LUKS provisioning installer that provides opt-in encryption tools and explicit device confirmation for Ubuntu administrators.; exact published README match: False. | Publish the README with the matching definition. |
| A2 | Topics | 4 | 4 | GitHub topics (9): bash, block-devices, cryptsetup, disk-encryption, encrypted-volumes, linux, luks, ubuntu, volume-provisioning. | — |
| A3 | Homepage URL | 2 | 1 | GitHub homepage: https://github.com/mikaeltorni/linux_luks_configuration/blob/master/README.md#disposable-vm-usage; HTTP status 200. GitHub README section serves as the start point. | A versioned release or registry page requires an artifact decision. |
| A4 | Name fit | 3 | 1.5 | Published slug `linux_luks_configuration`; public entrypoint uses install.sh or a separate executable name. | Retain the existing name and describe the entrypoint in the README. |
| A5 | Social preview | 3 | 0 | GraphQL usesCustomOpenGraphImage=False. | Use the reviewed local preview asset in the repository settings. |
| B1 | H1 | 3 | 1.5 | Published H1: Linux LUKS Configuration. | Publish the updated descriptive heading. |
| B2 | Value proposition | 3 | 1.5 | Published README definition and About exact match: False. | Publish the definition at the README opening. |
| B3 | Badges | 2 | 0 | 0 badge images found: none. Activity snapshot badges can go stale. | Publish the verified dynamic activity badges. |
| B4 | Visual proof | 3 | 0 | Published visual in first 40 lines: none. | Publish the component catalog preview where it is still local. |
| B5 | Instant start | 2 | 0 | Read the published opening and Ubuntu VM release checks. The full clone and catalog quickstart is only credited from published docs. | Publish the Ubuntu-verified catalog quickstart. |
| B6 | Navigation | 2 | 2 | 145 README lines with 0 early anchor links. | — |
| C1 | Required sections | 3 | 1.5 | Published sections include Safety model, Disposable-VM usage, Disclaimer, Installer lifecycle. | Keep substantive features, setup, usage and help easy to find. |
| C2 | Heading semantics | 3 | 1.5 | 1 H1 with first heading levels h1, h2, h3, h2, h2, h2. | Improve heading structure while preserving existing anchors. |
| C3 | Keyword coverage | 3 | 0 | Primary phrase LUKS provisioning installer; exact definition and heading coverage checked separately. | Publish the task-specific wording without repeating terms for ranking. |
| C4 | Runnable examples | 2 | 1 | 1/1 fences are language-tagged. The Ubuntu VM checked the component query. | Verify examples within their documented installation environments. |
| C5 | Accessible references | 2 | 2 | 1 rendered references; broken or private: none; inconclusive: none. | — |
| C6 | Positioning | 2 | 1 | Published scope, setup prerequisites and audience reviewed. | Publish the new use-case guidance. |
| D1 | Question-shaped FAQ | 3 | 0 | 0 question headings in published README. | Publish the project-specific FAQ where it is still local. |
| D2 | `llms.txt` | 2 | N/A | Owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 0 | Full About sentence present in published README: False. | Publish the matching definition. |
| D4 | Disambiguation | 2 | 1 | Compared against Ubuntu guided full-disk encryption and cryptsetup itself; publisher, purpose and platform were reviewed. | Keep platform and command names consistent in public descriptions. |
| D5 | Machine-readable metadata | 1 | 0 | Published package description and keywords exact and in scope: False. | Evaluate package or citation metadata that accurately describes the project. |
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
| I1 | Activity | 2 | 2 | Published HEAD b9c6920 2026-11-19 Merge branch 'fix/linux_luks_configuration_standalone-stack'; pushedAt=2026-11-25T10:15:03Z. See checked origin graph below. | — |
| I2 | Release cadence | 1 | 0 | 0 release records; no verified stable milestone. | Decide whether to publish a stable milestone. |
| I3 | Triage | 1 | 1 | GitHub REST listed 0 open issues/PRs. | — |
| I4 | Entry point | 1 | 0 | GitHub GraphQL pinned issues: 0; discussions enabled: False. | Approve and publish a pinned installation reference. |

### Recent default-branch commit graph (I1 evidence)

The fetched origin/master and GitHub commits API both returned `b9c6920c20ae00ae6ba9ed39eeef05d2ecca0c57`.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   b9c6920 2026-11-19 Merge branch 'fix/linux_luks_configuration_standalone-stack'
|\
| * 6b1b201 2026-11-19 docs: describe disposable LUKS installer verification
* | a7509ab 2026-11-19 Merge branch 'fix/linux_luks_configuration_standalone-stack'
|\|
| * 575f8bc 2026-11-19 fix: enforce explicit LUKS format consent
|/
*   8233f99 2026-10-25 Merge verified installer documentation
|\
| * 137ede2 2026-10-25 docs: document installer lifecycle and standalone support
* | ca3fe50 2026-10-25 Merge verified standalone lifecycle support
|\|
| * 8c198f9 2026-10-25 fix: refresh verified standalone selection support
* | 94bf9a4 2026-10-25 Merge validated standalone installer support
|\|
| * 72cd576 2026-10-25 fix: retain clean cancellation in standalone installer menus
* | a100cef 2026-10-25 Merge validated standalone installer support
|\|
| * fa05a82 2026-10-25 fix: apply validated shared installer lifecycle requests
```

### Verified local improvements

The prior About description was “(empty)”. Previous topics were empty. Previous homepage was empty. Source commit `3e28315` is on local `master`; score above uses only GitHub-served source and observed public metadata. The local Markdown rendered and includes the dynamic activity badge block and the Ubuntu-verified catalog query. Remaining local reference results: https://github.com/mikaeltorni/linux_luks_configuration/commits/master (inconclusive).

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
| None | None | 0 | No confirmed penalty. |

## Pending user actions

| Action | Why it needs the user | Exact command or draft |
| --- | --- | --- |
| Publish reviewed source docs | Approval is required to publish source changes. | `git -C /home/mk/projects/linux_luks_configuration push origin master` |
| Social preview | GitHub reports no custom image. | Settings → General → Social preview. Upload the verified 1280×640 local asset `docs/component-catalog.png`. |
| Versioned release or registry distribution | Requires choosing and supporting an artifact. | Review notes and confirm the distribution format before tagging and publishing. |
| Profile feature, directory submission or pinned quickstart | These are public account actions. | Draft title: Linux LUKS Configuration is a LUKS provisioning installer that provides opt-in encryption tools and explicit device confirmation for Ubuntu administrators. |

## Round history

| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-11-25 | 27.2/100 | Measured public baseline at b9c6920 after the MT Stack release. |
| 2 | 2026-11-25 | 36.4/100 | Applied GitHub metadata and verified local documentation at 3e28315; GitHub source measured at b9c6920. |
