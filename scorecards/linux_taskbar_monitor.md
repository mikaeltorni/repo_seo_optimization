# SEO Scorecard — linux_taskbar_monitor

- Canonical URL: <https://github.com/mikaeltorni/linux_taskbar_monitor>
- Round: 5   Date: 2026-10-04   Score: 57.4/100 (46.5/81 raw, 0 penalty)
- Verdict: in progress
- Remote status: GitHub identifies repository `R_kgDOStN3Ow` as public, non-archived, and not a fork, with default branch `master`. Published master HEAD is `1ea6f7089c86e9ceac33b99b652bce506ad26d18`, dated 2026-09-25; GitHub reports `pushedAt` 2026-09-25T16:01:47Z. The published README has the required activity badges at lines 3–5, descriptive panel-image alt text, and no link to the private helper repository.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | Ubuntu GNOME taskbar system monitor | Matches the tested platform and the panel-monitoring job performed by the standalone installer. |
| Secondary | GNOME Shell Resource Monitor installer; Ubuntu system status panel; GNOME Shell GPU and VRAM monitor; taskbar disk activity monitor; GNOME panel system metrics | Search results distinguish established upstream GNOME extensions; describe this repository as the Ubuntu installer and patch set for Resource Monitor. See [Resource Monitor on GNOME Extensions](https://extensions.gnome.org/extension/1634/resource-monitor/) and [GNOME System Monitor on GNOME Extensions](https://extensions.gnome.org/extension/120/system-monitor/). |
| Long-tail | show CPU and RAM usage in the Ubuntu 24.04 GNOME panel; install Resource Monitor on GNOME Shell 46; add GPU VRAM and disk activity to the Ubuntu GNOME top panel; configure Resource Monitor with per-disk activity on Ubuntu; run the GNOME Resource Monitor installer without sudo on Ubuntu | Each phrase describes a documented platform, installer path, or panel feature. |
| Confusable with | Upstream Resource Monitor GNOME Shell extension; GNOME System Monitor extension; desktop-wide taskbar and dock utilities | Search results surface these adjacent projects; the README should keep this project clearly identified as a standalone installer and patch set. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | gh repo view --json description → “Linux Taskbar Monitor is a standalone Ubuntu 24.04 taskbar system monitor for GNOME Shell 46.”; matches the README definition | — |
| A2 | Topics | 4 | 4 | gh repo view --json repositoryTopics → 11 relevant topics covering GNOME Shell, Linux, Ubuntu, GPU monitoring, Resource Monitor, and taskbar monitoring | — |
| A3 | Homepage URL | 2 | 0 | gh repo view --json homepageUrl → empty; no published site, package registry page, or release exists | Choose a truthful start page only if one becomes available; do not create a static site. |
| A4 | Name fit | 3 | 3 | Repository name linux_taskbar_monitor and README H1 identify the Linux taskbar monitor; rm-monitor is the documented helper binary | — |
| A5 | Social preview | 3 | 0 | gh repo view --json usesCustomOpenGraphImage → false | Upload and select a project-specific 1280×640 preview if desired. |
| B1 | H1 | 3 | 3 | README.md:1 → one H1 names Linux Taskbar Monitor and GNOME system status for Ubuntu | — |
| B2 | Value proposition | 3 | 3 | README.md:7-10 → the first prose sentence defines the standalone Ubuntu 24.04 / GNOME Shell 46 panel monitor and its metrics | — |
| B3 | Badges | 2 | 2 | Published master HEAD 1ea6f70 has Last commit, Commit activity, and Issues badges at README.md:3-5; all three badge images and all three destinations returned HTTP 200. | — |
| B4 | Visual proof | 3 | 3 | README.md:12 → the 805×50 GNOME panel capture resolves with HTTP 200, shows compact Resource Monitor values, and has descriptive alt text | — |
| B5 | Instant start | 2 | 1 | README.md:84 shows bash install.sh, but no three-line first-use result is beside it above the fold | Add a short, verified first-result example if it can remain safe and accurate. |
| B6 | Navigation | 2 | 2 | README.md is 414 lines; all 15 internal fragment links resolve to headings | — |
| C1 | Required sections | 3 | 1.5 | README has features, installation, usage, configuration, troubleshooting, FAQ, and license information; it has no substantive Contributing section or License heading | Add only truthful project-status sections if useful; owner policy excludes contribution files. |
| C2 | Heading semantics | 3 | 1.5 | README has one H1 and ordered H2/H3 levels, but generic headings include Installation, Configuration, FAQ, and Disclaimer | Make headings more specific where they improve navigation. |
| C3 | Keyword coverage | 3 | 1.5 | The primary term appears in README.md:1 and 7-10, but fewer than two H2 headings contain the primary keyword; several adjacent terms appear naturally | Add keyword-bearing H2 wording only where it reads naturally. |
| C4 | Runnable examples | 2 | 1 | README fenced blocks are language-tagged and safe list/detect commands match current installer output; examples such as --select a,b and --configure-component ID use placeholders, and install commands were not run because they change desktop state | Replace invalid placeholders with real component IDs; verify mutating install commands in a safe test environment before claiming them. |
| C5 | Accessible references | 2 | 2 | All 15 internal fragments resolve; all three badge images and destinations, the Resource Monitor link, repository clone URL, and panel image return HTTP 200; the image alt text describes the panel | — |
| C6 | Positioning | 2 | 2 | README.md:68 and 389-392 identify the upstream Resource Monitor extension and distinguish this installer from desktop-wide panel behavior | — |
| D1 | Question-shaped FAQ | 3 | 3 | README.md:354-384 has five question headings with answers checked against platform notes, installer help, component manifest, and CLI output | — |
| D2 | llms.txt | 2 | N/A | Owner policy excludes llms.txt; the README and About text carry the definition | — |
| D3 | Definitional sentence | 2 | 2 | GitHub About description and README.md:7-10 use the same sentence as the GitHub About description for the project and tested platform | — |
| D4 | Disambiguation | 2 | 2 | README.md:7-10 and 68 explain that this project patches the upstream Resource Monitor extension rather than being the upstream extension itself | — |
| D5 | Machine-readable metadata | 1 | 0 | Cargo.toml describes unpublished helper binaries for the installer, not the About definition or keyword model; no CITATION.cff exists | Decide whether citation metadata is appropriate for this standalone installer. |
| E1 | License | 3 | 3 | LICENSE.md and gh repo view --json licenseInfo → MIT License / SPDX MIT; README names the MIT license | — |
| E2 | Community files | 2 | N/A | Owner policy excludes community and contribution files for every public repository; gh api community/profile reports those files absent | — |
| E3 | Templates | 2 | N/A | Owner policy excludes issue and pull-request templates for every public repository; gh api community/profile reports them absent | — |
| E4 | Community Standards | 3 | N/A | Owner policy excludes E2-E4 for public repositories; GitHub community/profile currently reports health_percentage 42 | — |
| F1 | Published site | 2 | N/A | Owner policy excludes static docs sites and GitHub Pages | — |
| F2 | Titles and descriptions | 2 | N/A | Owner policy excludes static docs sites | — |
| F3 | Share cards | 2 | N/A | Owner policy excludes static docs sites | — |
| F4 | Crawlability | 2 | N/A | Owner policy excludes robots.txt and sitemap.xml | — |
| F5 | Structured data | 2 | N/A | Owner policy excludes static docs sites | — |
| G1 | Published artifact | 3 | 0 | gh release list is empty; Cargo.toml sets publish = false | Publish only if a stable, supportable artifact is intentionally chosen. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No registry artifact exists; Cargo.toml package description is for internal helper binaries and has no keywords | Reassess if the project adopts a package registry. |
| G3 | Releases | 2 | 0 | gh release list and git tag --sort=-creatordate returned no releases or tags | Create a release only when a stable distributable milestone is ready. |
| G4 | Install parity | 2 | 0 | README install path is bash install.sh; there is no published artifact whose installation can be compared | — |
| H1 | Own-network cross-links | 3 | 0 | gh search code linux_taskbar_monitor --owner mikaeltorni returned no matches; README links to upstream Resource Monitor and a private framework, not a reciprocal public owner project | Add reciprocal links only where they help both public projects. |
| H2 | Directories and lists | 3 | 0 | Searches for GNOME Shell and Ubuntu monitor directories surfaced upstream extension listings, not this installer | Choose relevant directories before drafting submissions; do not submit without owner approval. |
| H3 | Canonical write-up | 2 | 0 | Exact-name web searches for linux_taskbar_monitor and Linux Taskbar Monitor surfaced unrelated taskbar-monitor projects; no owner-controlled write-up or pinned discussion surfaced | Create a write-up only if the owner wants an external publication. |
| H4 | Profile surfaces | 2 | 0 | GitHub pinnedItems lists FluxImageGenerationAgentSystem, luna_prompts_contest_solutions, prompt_engineering_for_software_development, and programming_prompts; linux_taskbar_monitor is absent | Pin this repository and name it in the profile README only if the owner considers it a flagship. |
| I1 | Activity | 2 | 2 | See the measured default-branch graph below: published master HEAD 1ea6f70 is dated 2026-09-25, “Merge branch 'docs/linux_taskbar_monitor_seo-linux-taskbar-monitor-2026-09-25'”; GitHub `pushedAt` is 2026-09-25T16:01:47Z | — |
| I2 | Release cadence | 1 | 0 | gh release list returned no releases; README does not claim stable and complete | Add a release only when a stable distributable milestone is ready. |
| I3 | Triage | 1 | 1 | GitHub API returned no open issues and no open pull requests | — |
| I4 | Entry point | 1 | 0 | No pinned issue or discussion leading to the quickstart was recorded | Pin a quickstart issue only if the repository adopts public support triage. |

### Recent default-branch commit graph (I1 evidence)

Captured from `origin/master` after fetching `refs/heads/master`; GitHub API and the local remote-tracking ref both matched `1ea6f7089c86e9ceac33b99b652bce506ad26d18`.

Command:

~~~bash
git log --graph --oneline --date=short --no-decorate \
  --pretty=format:'%h %ad %s' -n 12 "origin/master" \
  | sed 's/[[:space:]]*$//'
~~~

Captured output:

~~~text
*   1ea6f70 2026-09-25 Merge branch 'docs/linux_taskbar_monitor_seo-linux-taskbar-monitor-2026-09-25'
|\
| * 7681115 2026-09-25 docs(readme): add repository activity badges
* | b30c450 2026-09-25 Merge README accessibility and public link corrections
|\|
| * e4ad85f 2026-09-25 docs(readme): improve panel image and public links
* |   7db7cdf 2026-09-25 merge: fix VM taskbar installation
|\ \
| |/
|/|
| * 3ba97f2 2026-09-25 fix(installer): complete standalone defaults and sudo staging
* |   cda4a25 2026-09-25 Merge branch 'docs/linux_taskbar_monitor_remove-shared-workflow'
|\ \
| |/
|/|
| * b409634 2026-09-25 docs: remove shared workflow boilerplate
|/
* 2e9eb36 2026-09-25 Update README.md
*   3d74cca 2026-09-24 merge linux taskbar monitor FAQ
|\
| * d38b688 2026-09-24 docs: add installer FAQ
|/
*   389290f 2026-09-23 Merge branch 'docs/linux_taskbar_monitor_seo-linux-taskbar-monitor-2026-09-23'
|\
~~~

## Not applicable
| ID | Reason |
| --- | --- |
| D2 | llms.txt out of scope by owner policy |
| E2 | Community and contribution files are out of scope for every public repository |
| E3 | Issue and pull-request templates are out of scope for every public repository |
| E4 | Community Standards checklist is N/A with the public community-file exclusion |
| F1 | Static docs site out of scope by owner policy |
| F2 | Static docs site out of scope by owner policy |
| F3 | Static docs site out of scope by owner policy |
| F4 | Static docs site out of scope by owner policy |
| F5 | Static docs site out of scope by owner policy |

## Penalties
| ID | Penalty | Points | Evidence |
| --- | --- | ---: | --- |
| — | No penalties | 0 | All 15 internal fragments resolve; the three badge images and destinations, the Resource Monitor link, and panel image return HTTP 200. |

## Pending user actions
| Action | Why it needs the user | Exact command / draft |
| --- | --- | --- |
| Upload and select a custom social preview | This GitHub settings change needs a real project-specific image. | Create/select a 1280×640 project preview in repository settings. |
| Consider release/package publication | Cargo.toml currently disables publication, and no stable release artifact exists. | Owner decision required; no release or package has been created. |
| Consider external directory or canonical write-up | No relevant listing or owner-controlled write-up was found, and submissions/publications need owner approval. | Draft for approval only after choosing a relevant venue. |
| Consider profile pin and quickstart pointer | Pinning and profile updates are owner-controlled surfaces; no pinned quickstart issue or discussion exists. | Owner decision required; nothing was changed on the profile. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-09-23 | 43.2/100 | Fresh private-repository baseline; improved the README title, definition, and navigation, verified its local links and installer help/list surfaces, and measured authenticated GitHub metadata. |
| 2 | 2026-09-23 | 50.0/100 | Updated the GitHub About description to match the README and added six focused topics; rechecked remote metadata, branch activity, release and issue state, README links, installer help/list commands, and the registry. |
| 3 | 2026-09-24 | 54.5/100 | Added five verified FAQ answers, linked from the contents map; kept the README aligned with the installer CLI and platform boundary, then confirmed the private remote update. |
| 4 | 2026-09-25 | 54.9/100 | Reconciled the same GitHub repository ID as public, recorded the latest published commit graph, refreshed all criteria, and verified the panel alt text and README links; no penalties remain. |
| 5 | 2026-10-04 | 57.4/100 | Refreshed published metadata, README links and structure, repository health, registry, and commit-graph evidence; activity badges published on master now earn 2 B3 points. |
