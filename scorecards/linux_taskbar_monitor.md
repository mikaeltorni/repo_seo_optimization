# SEO Scorecard — linux_taskbar_monitor

- Canonical URL: <https://github.com/mikaeltorni/linux_taskbar_monitor>
- Round: 7   Date: 2026-11-25   Score: 64.8/100 (52.5/81 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `e83d82c8597e44f86bc21f0dcf286ad344588032`. GitHub repository ID `R_kgDOStN3Ow`; visibility public.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | Ubuntu GNOME system monitor | Compact top-panel resource metrics on Ubuntu 24.04 and GNOME Shell 46. |
| Secondary | GNOME panel, Resource Monitor extension, GPU VRAM, CPU memory disk, Rust patch helper | Established concepts supported by the documented interface. |
| Long-tail | show Ubuntu CPU activity in the GNOME top panel, display GPU VRAM on GNOME Shell 46, hide the ethernet icon in Resource Monitor, configure disk metrics per drive, open the top process popup | Concrete setup queries answered by the docs. |
| Confusable with | upstream Resource Monitor, GNOME System Monitor, and other panel metric extensions | Distinguish the project using the command and scope from the README. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | GitHub About: Linux Taskbar Monitor is an Ubuntu GNOME system monitor installer that adds CPU, memory, disk, network, and GPU metrics to the GNOME panel. | — |
| A2 | Topics | 4 | 4 | GitHub returned 13 topics: gnome-shell-extension, gpu-monitoring, system-monitor, taskbar, ubuntu, gnome-shell, linux, resource-monitor, system-monitoring, taskbar-monitor, ubuntu-desktop, gnome-panel, system-metrics. | — |
| A3 | Homepage URL | 2 | 0 | GitHub homepage field: empty. | Use a canonical start URL when there is an eligible published release or registry page. |
| A4 | Name fit | 3 | 3 | `linux_taskbar_monitor` describes Ubuntu GNOME system monitor. | — |
| A5 | Social preview | 3 | 1.5 | GitHub usesCustomOpenGraphImage=False; repository preview file present=True. | Set a reviewed 1280×640 image in GitHub Settings. |
| B1 | H1 | 3 | 3 | Rendered H1s (1): Linux Taskbar Monitor — Ubuntu GNOME System Monitor. | — |
| B2 | Value proposition | 3 | 3 | README opening is present. | — |
| B3 | Badges | 2 | 2 | Published README has all three activity badge kinds. | — |
| B4 | Visual proof | 3 | 3 | Opening README has a real 805×50 GNOME panel screenshot from its project attachment, with descriptive alt text; the image fetched successfully. | — |
| B5 | Instant start | 2 | 1 | The published opening shows the standalone component query, verified without network downloads. Live metrics and the process popup were previously verified on the Ubuntu X11 VM. | Add a short verified setup example near the top. |
| B6 | Navigation | 2 | 2 | README has 531 lines and 15 rendered section links. | — |
| C1 | Required sections | 3 | 3 | Rendered sections include Ubuntu GNOME system monitor quickstart, Contents, Supported platforms, What it installs, Technology Stack, Installation. | — |
| C2 | Heading semantics | 3 | 3 | Rendered headings: 26 including 1 H1 and 17 H2. | — |
| C3 | Keyword coverage | 3 | 1.5 | Measured keyword is 'Ubuntu GNOME system monitor'. Rendered H1: Linux Taskbar Monitor — Ubuntu GNOME System Monitor. | Use the phrase naturally in the project introduction and relevant guides. |
| C4 | Runnable examples | 2 | 1 | 8 rendered fenced blocks, 0 untagged. Verification remains limited to listed project checks. | Keep candidate commands runnable and document their prerequisites. |
| C5 | Accessible references | 2 | 2 | 24 rendered links. Confirmed inaccessible to the intended reader: none. Inconclusive: none. | — |
| C6 | Positioning | 2 | 2 | README identifies upstream Resource Monitor ownership and separately describes the patches, panel behavior and platform support. | — |
| D1 | Question-shaped FAQ | 3 | 3 | 5 question headings rendered in the README. | — |
| D2 | llms.txt | 2 | N/A | Central owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 2 | Exact About definition occurs in the rendered README. | — |
| D4 | Disambiguation | 2 | 2 | GitHub slug and metadata identify Ubuntu GNOME system monitor. | — |
| D5 | Machine-readable metadata | 1 | 0 | No confirmed published package or citation metadata aligned to About. | Align project metadata where the package or manifest supports it. |
| E1 | License | 3 | 3 | GitHub SPDX MIT. Tracked root legal files: LICENSE.md. | — |
| E2 | Community files | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E3 | Templates | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E4 | Community Standards | 3 | N/A | Owner policy excludes public community and contribution files. | — |
| F1 | Published site | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F2 | Titles and descriptions | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F3 | Share cards | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F4 | Crawlability | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F5 | Structured data | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| G1 | Published artifact | 3 | 0 | GitHub released artifacts: 0. No separate eligible fork/product artifact was verified. | Assess a source release only with a supported distribution and owner approval. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No separately verified artifact metadata to compare with GitHub About. | Check description and support links if an artifact is adopted. |
| G3 | Releases | 2 | 0 | GitHub output: 0 release records and 0 tag records in the measured page. | Prepare release notes for a supported milestone. |
| G4 | Install parity | 2 | 0 | No independent published artifact was available for a parity run. | Verify a release end to end once approved. |
| H1 | Own-network cross-links | 3 | 1.5 | The published Window Count guide reciprocates this guide’s descriptive Window Count link. The Automatic Window Tiling guide links to Monitor. | Link genuinely related public owners where the guides complement each other. |
| H2 | Directories and lists | 3 | 0 | No relevant listing or reviewed submissions were recorded. | Draft only relevant submissions under an in-scope directory’s rules. |
| H3 | Canonical write-up | 2 | 0 | No canonical project write-up outside the README was verified. | Prepare a guide for a distinct reader need if publication is authorized. |
| H4 | Profile surfaces | 2 | 0 | No confirmed owner-profile placement was recorded. | Record profile evidence if the owner selects this for promotion. |
| I1 | Activity | 2 | 2 | HEAD e83d82c (2026-11-25, Merge branch 'docs/linux_taskbar_monitor_mt-stack-seo') matches origin/master; pushedAt=2026-11-25T04:36:20Z. See graph below. | — |
| I2 | Release cadence | 1 | 0 | GitHub shows 0 releases; no verified current stable milestone. | Evaluate cadence on an approved release. |
| I3 | Triage | 1 | 1 | Open issue/PR records: 0; Issues enabled=True. | — |
| I4 | Entry point | 1 | 0 | Pinned issues: 0; Discussions enabled=False. | A pinned quickstart requires an explicit external publication decision. |

### Recent default-branch commit graph (I1 evidence)

Matched the authenticated GitHub API commit and fetched origin/master.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   e83d82c 2026-11-25 Merge branch 'docs/linux_taskbar_monitor_mt-stack-seo'
|\
| * 57d5c4f 2026-11-25 docs: improve GNOME system monitor discovery
|/
*   fb58321 2026-11-14 Merge obsolete test configuration cleanup
|\
| * 4d10772 2026-11-14 chore: remove empty pytest configuration
* | ee9f8db 2026-11-14 Merge monitor documentation cleanup
|\|
| * 3efba72 2026-11-14 docs: remove obsolete publication note
|/
*   df7be93 2026-10-25 Merge verified installer documentation
|\
| * d99e4f8 2026-10-25 docs: document installer lifecycle and standalone support
* | ff19898 2026-10-25 Merge verified standalone lifecycle support
|\|
| * 1486a59 2026-10-25 fix: refresh verified standalone selection support
* | a7c239b 2026-10-25 Merge shared monitor lifecycle parsing
|\|
| * 096cfac 2026-10-25 fix: route monitor lifecycle through maintained installer parsing
|/
```

### Verified local changes

GitHub master at `e83d82c` contains README commit `57d5c4f`. All 24 rendered destinations resolve and the tracked 1280×640 preview uses the published GNOME panel screenshot.

### GitHub topics verification (2026-12-08)

- Before: gnome-panel, gnome-shell, gnome-shell-extension, gpu-monitoring, linux, resource-monitor, system-metrics, system-monitor, system-monitoring, taskbar, taskbar-monitor, ubuntu, ubuntu-desktop
- After: bash, gnome-panel, gnome-shell, gnome-shell-extension, gpu-monitoring, linux, resource-monitor, rust, system-metrics, system-monitor, system-monitoring, taskbar, taskbar-monitor, ubuntu, ubuntu-desktop

Verified with `gh repo view mikaeltorni/linux_taskbar_monitor --json repositoryTopics`.
The historical round score stays tied to its measured evidence.

### GitHub About link (2026-12-08)

GitHub's homepage field changed from empty to <https://github.com/mikaeltorni/linux_taskbar_monitor#ubuntu-gnome-system-monitor-quickstart>.
The public page returned HTTP 200 and rendered the quickstart anchor.
A fresh public clone ran `bash install.sh --list-components` from that
quickstart and returned the owner catalog. GitHub returned the new homepage
and the same branch, description and topics. Earlier scores remain tied to
their measured evidence.

### Local package and quickstart metadata (2026-12-08)

Commit `bd943be` adds the canonical URL, tested quickstart homepage and five
related keywords to the Rust helper manifest. Offline locked Cargo metadata
differed only in those fields. Commit `2105274` adds the canonical clone,
checkout and component-catalog commands. A fresh public clone printed the
catalog using those commands. Both commits are merged into local master.

## Not applicable
| ID | Reason |
| --- | --- |
| D2 | Central owner policy excludes llms.txt. |
| E2 | Owner policy excludes public community and contribution files. |
| E3 | Owner policy excludes public community and contribution files. |
| E4 | Owner policy excludes public community and contribution files. |
| F1 | Central owner policy excludes independent documentation websites. |
| F2 | Central owner policy excludes independent documentation websites. |
| F3 | Central owner policy excludes independent documentation websites. |
| F4 | Central owner policy excludes independent documentation websites. |
| F5 | Central owner policy excludes independent documentation websites. |

## Penalties
| ID | Penalty | Points | Evidence |
| --- | --- | ---: | --- |
| None | None | 0 | No confirmed penalty instance in the measured checkout. |

## Pending user actions
| Action | Why it needs the user | Exact command or draft |
| --- | --- | --- |
| Publish the verified quickstart and helper metadata | Local commits `bd943be` and `2105274` await publication authorization. Review outgoing commits before pushing. | `git -C /home/mk/projects/linux_taskbar_monitor push origin master` |
| Set the social preview | The 1280×640 image is ready. | Upload `docs/social-card.png` in Settings → General → Social preview. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-09-23 | 43.2/100 | Fresh private-repository baseline; improved the README title, definition, and navigation, verified its local links and installer help/list surfaces, and measured authenticated GitHub metadata. |
| 2 | 2026-09-23 | 50.0/100 | Updated the GitHub About description to match the README and added six focused topics; rechecked remote metadata, branch activity, release and issue state, README links, installer help/list commands, and the registry. |
| 3 | 2026-09-24 | 54.5/100 | Added five verified FAQ answers, linked from the contents map; kept the README aligned with the installer CLI and platform boundary, then confirmed the private remote update. |
| 4 | 2026-09-25 | 54.9/100 | Reconciled the same GitHub repository ID as public, recorded the latest published commit graph, refreshed all criteria, and verified the panel alt text and README links; no penalties remain. |
| 5 | 2026-10-04 | 57.4/100 | Refreshed published metadata, README links and structure, repository health, registry, and commit-graph evidence; activity badges published on master now earn 2 B3 points. |
| 6 | 2026-11-25 | 53.1/100 | Recorded live About and 13 relevant topics, refreshed GitHub measurement, and verified local README and preview commit 57d5c4f. |
| 7 | 2026-11-25 | 64.8/100 | Verified the revised default-branch README, linked quickstart, screenshot-based preview and reciprocal Window Count link. |
