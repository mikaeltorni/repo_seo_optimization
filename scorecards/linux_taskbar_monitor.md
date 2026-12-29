# SEO Scorecard — linux_taskbar_monitor

- Canonical URL: <https://github.com/mikaeltorni/linux_taskbar_monitor>
- Round: 8   Date: 2026-12-08   Score: 64.2/100 (52/81 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `b95a4c2b1188232087aa3f2f0bc1baf5fffa2c34` on 2026-12-29. Public repository ID `R_kgDOStN3Ow`.
- The score and penalties reflect the dated round above. The 2026-12-29 publication check updates B3 and I1 evidence only.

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
| A1 | About description | 3 | 3 | GitHub About matches the published README definition: Linux Taskbar Monitor is an Ubuntu GNOME system monitor installer that adds CPU, memory, disk, network, and GPU metrics to the GNOME panel. | — |
| A2 | Topics | 4 | 4 | GitHub lists 15 relevant topics: bash, gnome-panel, gnome-shell, gnome-shell-extension, gpu-monitoring, linux, resource-monitor, rust, system-metrics, system-monitor, system-monitoring, taskbar, taskbar-monitor, ubuntu, ubuntu-desktop. Bash and Rust match the published installer and helper. | — |
| A3 | Homepage URL | 2 | 1 | The GitHub About link https://github.com/mikaeltorni/linux_taskbar_monitor#ubuntu-gnome-system-monitor-quickstart resolves to the rendered, tested component quickstart. | A separately published release or registry entry would meet the broader criterion. |
| A4 | Name fit | 3 | 3 | The canonical GitHub name and clone directory describe the taskbar monitor installer. | — |
| A5 | Social preview | 3 | 1.5 | GitHub usesCustomOpenGraphImage is false. The published social card is 1280 × 640. | Set the existing card as the preview. |
| B1 | H1 | 3 | 3 | One published H1 reads Linux Taskbar Monitor — Ubuntu GNOME System Monitor. | — |
| B2 | Value proposition | 3 | 3 | Opening prose explains the CPU, memory, disk, network and GPU metrics before the quickstart. | — |
| B3 | Badges | 2 | 2 | Scored round — All three opening activity badges and their destinations returned HTTP 200. SVG labels show yesterday, 21/month and zero open. Update on 2026-12-29 — At `b95a4c2`, the README opening has Last commit, Commit activity and Issues. All three images and their three GitHub destinations returned HTTP 200. | — |
| B4 | Visual proof | 3 | 3 | The opening attachment returned HTTP 200. Its descriptive alt text identifies compact Resource Monitor metrics in the GNOME panel. | — |
| B5 | Instant start | 2 | 1 | The published component command ran in a clean clone and listed refresh interval and gradient color controls. The published example starts from an existing checkout. | Publish the local three-command clone-and-preview guide. |
| B6 | Navigation | 2 | 2 | The 551-line README includes contents and 15 verified section anchors. | — |
| C1 | Required sections | 3 | 3 | The README covers supported platforms, installation, component selection, configuration, troubleshooting FAQs and MIT licensing. | — |
| C2 | Heading semantics | 3 | 1.5 | Heading levels are consecutive. Most sections indicate their purpose; generic labels such as Extended Features and Technology Stack are less specific. | Use more specific headings when modifying those sections. |
| C3 | Keyword coverage | 3 | 1.5 | The primary term appears in the H1, first project sentence and quickstart H2. Additional headings and prose cover panel spacing, low-resource flashing and process popups. | Keep reader-facing terms in related task guides. |
| C4 | Runnable examples | 2 | 1 | All eight fences use language tags. The component query and 177 Rust tests passed from the published clone. Applying live GNOME desktop changes was not exercised. | Verify applied examples in a disposable Ubuntu session. |
| C5 | Accessible references | 2 | 2 | Ten unique Markdown/image destinations returned HTTP 200, and all 15 section anchors matched. The screenshot has descriptive alt text. | — |
| C6 | Positioning | 2 | 2 | The README identifies the upstream Resource Monitor extension, Ubuntu/GNOME version support and the patcher's optional configuration. | — |
| D1 | Question-shaped FAQ | 3 | 3 | Five question-shaped FAQ headings cover privileges, supported platforms, component inspection, selection and reconfiguration. | — |
| D2 | llms.txt | 2 | N/A | Central owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 2 | GitHub About and the published README use the same definition. | — |
| D4 | Disambiguation | 2 | 2 | The README distinguishes this installer from upstream Resource Monitor, which appeared in the Ubuntu GNOME system monitor search on GNOME Extensions. | — |
| D5 | Machine-readable metadata | 1 | 0 | Published Cargo metadata describes the installer helper but lacks project links and keywords. The validated canonical fields are on local master. | Publish the verified local helper metadata. |
| E1 | License | 3 | 3 | GitHub recognizes MIT, the README names it and the published Cargo manifest declares MIT. | — |
| E2 | Community files | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E3 | Templates | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E4 | Community Standards | 3 | N/A | GitHub community profile reports 42%. Community files are excluded by owner policy. | — |
| F1 | Published site | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F2 | Titles and descriptions | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F3 | Share cards | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F4 | Crawlability | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F5 | Structured data | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| G1 | Published artifact | 3 | 0 | GitHub returned zero releases or tags. No separately published installer artifact was verified. | Review a supported artifact if requested. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No verified registry or release metadata to compare with About. | Verify parity if an artifact is published. |
| G3 | Releases | 2 | 0 | GitHub reports zero releases and tags, and the published tree has no CHANGELOG. | Prepare release notes after choosing a release. |
| G4 | Install parity | 2 | 0 | The component catalog ran from source. No independently published artifact was verified. | Verify the release if an artifact is published. |
| H1 | Own-network cross-links | 3 | 1.5 | The published hub and Linux Taskbar Window Count link reciprocally. Linux Automatic Window Tiling links to Monitor; the Monitor README links to the window-count project and the hub. | Review whether the tiling guide helps monitor users. |
| H2 | Directories and lists | 3 | 0 | An exact canonical-slug directory search did not establish a qualifying listing. The upstream GNOME Extensions listing belongs to Resource Monitor. | Evaluate relevant installer directories before drafting a submission. |
| H3 | Canonical write-up | 2 | 0 | The published README contains the installation guide. No separate canonical write-up was verified. | Evaluate a distinct guide if readers need one. |
| H4 | Profile surfaces | 2 | 0 | The repository is absent from the four public profile pins and the profile README endpoint returned 404. | Profile placement requires owner approval. |
| I1 | Activity | 2 | 2 | Published HEAD b95a4c2 2026-12-29 Merge branch 'docs/linux_taskbar_monitor_guidance' matches origin/master. GitHub pushedAt=2026-12-29T16:39:28Z. See the graph below. | — |
| I2 | Release cadence | 1 | 0 | No GitHub releases and no published stable-release statement. | Recheck after an approved release. |
| I3 | Triage | 1 | 1 | GitHub GraphQL shows zero open issue and pull request records. | — |
| I4 | Entry point | 1 | 0 | GitHub GraphQL returned zero pinned issues and zero discussions. | Publishing a pinned quickstart requires approval. |

### Recent default-branch commit graph (I1 evidence)

On 2026-12-29, GitHub’s commits API and the fetched `origin/master` agreed on `b95a4c2b1188232087aa3f2f0bc1baf5fffa2c34`.
The published tree includes a root `CITATION.cff`. The README links to MT Stack.

The previous publication instructions targeted an earlier branch state. Review any remaining changes against this published revision before choosing what to release.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   b95a4c2 2026-12-29 Merge branch 'docs/linux_taskbar_monitor_guidance'
|\
| * 845adb3 2026-12-29 docs: explain how to load monitor changes on GNOME
| * 4cb7bb1 2026-12-29 fix: preserve executable mode for the installer safety helper
|/
*   a54c6ef 2026-12-29 Merge branch 'docs/linux_taskbar_monitor_installer-performance'
|\
| * d2637c4 2026-12-29 docs(linux_taskbar_monitor): guide efficient installer updates
|/
*   b17f623 2026-12-25 Merge branch 'chore/linux_taskbar_monitor_refresh-installer-support'
|\
| * 049b468 2026-12-25 chore(installer): refresh shared installer support
|/
*   c6d7347 2026-12-25 Merge branch 'refactor/linux_taskbar_monitor_rust-overhaul'
|\
| * ada3a20 2026-12-25 refactor: test shipped colour code and drop its unused copy
| * 5bd29e8 2026-12-25 refactor: write window rules with rm-monitor
| * a1872dc 2026-12-25 refactor: install and configure the core with rm-monitor
| * 445c86c 2026-12-25 fix: keep the working extension when a core patch fails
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

### Local citation and documentation review

The local default branch carries citation commit `b843fa0`. Its `CITATION.cff` passed the CFF 1.2.0 schema check and matches the current GitHub About description, canonical repository URL, and existing MIT license. Review branch `docs/linux_taskbar_monitor_seo-publication` at `de1e7f2` contains only the reviewed `README.md` and `CITATION.cff` changes on top of the exact published head. Published points still reflect GitHub.

The reviewed clone-to-catalog quickstart returned 9 components in a fresh public clone.

### GitHub taskbar topics

The [published README](https://github.com/mikaeltorni/linux_taskbar_monitor/blob/1e353bb27fbca96f65690e7009eb3138533d88fb/README.md)
documents NVIDIA GPU enumeration and separate activation steps for X11 and Wayland. GitHub confirmed `nvidia`, `x11`, `wayland` alongside the existing topics.
The scored round retains its originally measured evidence.

### CPU monitoring topic verification (2026-12-08)

The [published README](https://github.com/mikaeltorni/linux_taskbar_monitor/blob/1e353bb27fbca96f65690e7009eb3138533d88fb/README.md) documents live CPU usage in the GNOME panel and CPU activity history. GitHub lists `cpu-monitoring` alongside all 19 previous topics. GitHub search also returns this project for the `topic:cpu-monitoring` filter.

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
| None | None | 0 | All ten Markdown/image destinations and three badges resolved; no penalty was established in this round. |

## Pending user actions
| Action | Why it needs the user | Exact command or draft |
| --- | --- | --- |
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
| 8 | 2026-12-08 | 64.2/100 | Re-audited the published branch, homepage, 15 topics, three badges, ten URLs and 177 Rust tests in an isolated clone. |
