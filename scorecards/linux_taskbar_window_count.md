# SEO Scorecard — linux_taskbar_window_count

- Canonical URL: <https://github.com/mikaeltorni/linux_taskbar_window_count>
- Round: 4   Date: 2026-12-08   Score: 64.2/100 (52/81 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `4052d6f69e63f9faa1ec3d652684e1bda98b054f` on 2026-12-29. Public repository ID `R_kgDOS32qVA`.
- The score and penalties reflect the dated round above. The 2026-12-29 publication check updates B3 and I1 evidence only.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | GNOME taskbar window count | App-icon badges that show how many windows are open on the icon’s monitor and workspace. |
| Secondary | GNOME Shell extension, multi-monitor window badges, Ubuntu Dock, Dash to Panel, workspace scope | Established concepts supported by the documented interface. |
| Long-tail | count windows on GNOME Ubuntu Dock, show per-app badges on each monitor, count apps on all GNOME workspaces, change taskbar badge threshold, reposition a window count on vertical panels | Concrete setup queries answered by the docs. |
| Confusable with | notification dots and generic dock task indicators | Distinguish the project using the command and scope from the README. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | GitHub About matches the published README definition: Linux Taskbar Window Count is a GNOME Shell extension that shows per-app window counts on taskbar icons by monitor and workspace. | — |
| A2 | Topics | 4 | 4 | GitHub lists 14 relevant topics: dash-to-panel, gnome, gnome-shell, gnome-shell-extension, javascript, linux, multi-monitor, taskbar, taskbar-badges, ubuntu, ubuntu-dock, window-count, window-management, workspace. JavaScript matches the tracked GNOME Shell extension. | — |
| A3 | Homepage URL | 2 | 1 | GitHub About links to https://github.com/mikaeltorni/linux_taskbar_window_count#gnome-taskbar-window-count-quickstart. The rendered anchor resolves to the tested component preview. | A separately published release or registry entry would meet the broader criterion. |
| A4 | Name fit | 3 | 3 | The canonical GitHub name and clone directory describe the taskbar window-count feature. | — |
| A5 | Social preview | 3 | 1.5 | GitHub usesCustomOpenGraphImage is false. The published social card is 1280 × 640. | Set the existing card as the preview. |
| B1 | H1 | 3 | 3 | One published H1 reads Linux Taskbar Window Count for GNOME Shell. | — |
| B2 | Value proposition | 3 | 3 | The opening definition explains per-app window counts on taskbar icons by monitor and workspace. | — |
| B3 | Badges | 2 | 2 | Scored round — All three opening activity badges and the three Ubuntu, GNOME and MIT badges resolved with their destinations. Activity labels showed yesterday, 22/month and zero open. Update on 2026-12-29 — At `4052d6f`, the README opening has Last commit, Commit activity and Issues. All three images and their three GitHub destinations returned HTTP 200. | — |
| B4 | Visual proof | 3 | 3 | The published window-count-scope SVG returned HTTP 200. Its alt text explains which monitor shows a count of three. | — |
| B5 | Instant start | 2 | 1 | The published quickstart's component command ran in a clean clone and listed badge position and count threshold. The published example starts from an existing checkout. | Publish the local three-command clone-and-preview example. |
| B6 | Navigation | 2 | 2 | The 409-line README includes a contents list and 14 valid section anchors. | — |
| C1 | Required sections | 3 | 3 | README documents setup prerequisites, GNOME deployment, badge configuration, tests, troubleshooting FAQs and MIT licensing. | — |
| C2 | Heading semantics | 3 | 1.5 | Published headings range from H1 to H3. Task-specific headings describe setup and customization; generic logging and test headings cover maintenance. | Improve generic headings when updating those sections. |
| C3 | Keyword coverage | 3 | 1.5 | GNOME, taskbar and window count occur in the H1 and opening. The quickstart and component headings include related phrases; the primary phrase is not repeated in two H2s. | Preserve natural wording in task guides. |
| C4 | Runnable examples | 2 | 1 | All 13 fences have language labels. The clean component query and 35 Node tests passed. Desktop commands were not applied to the live GNOME session. | Verify applied examples in a disposable Ubuntu session. |
| C5 | Accessible references | 2 | 2 | 17 unique Markdown destinations returned HTTP 200. All 14 section anchors resolve, and the window-count image has descriptive alt text. | — |
| C6 | Positioning | 2 | 2 | The opening and FAQ clarify badge threshold, monitor and workspace scope, supported docks and tested GNOME version. | — |
| D1 | Question-shaped FAQ | 3 | 3 | Five question-shaped FAQ headings cover badge threshold, workspace scope, monitor scope, supported versions and component inspection. | — |
| D2 | llms.txt | 2 | N/A | Central owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 2 | The published README and GitHub About use the same definition. | — |
| D4 | Disambiguation | 2 | 2 | About and the README specify per-monitor application window counts. Current GNOME badge searches surfaced notification counts and generic docks, which the window-count terms disambiguate. | — |
| D5 | Machine-readable metadata | 1 | 0 | The published private package.json has no description, keywords or canonical repository fields; the Rust manifest describes its helper. Local package metadata is ready. | Publish the verified local package metadata. |
| E1 | License | 3 | 3 | GitHub recognizes MIT, the published README names and links it, and LICENSE.md returned HTTP 200. | — |
| E2 | Community files | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E3 | Templates | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E4 | Community Standards | 3 | N/A | GitHub community profile reports 42%. Community files are excluded by owner policy. | — |
| F1 | Published site | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F2 | Titles and descriptions | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F3 | Share cards | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F4 | Crawlability | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F5 | Structured data | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| G1 | Published artifact | 3 | 0 | GitHub returned zero releases or tags. No separately published extension artifact was verified. | Review a supported artifact if requested. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No verified registry or release metadata to compare with About. | Verify parity if an artifact is published. |
| G3 | Releases | 2 | 0 | GitHub returned no release or tag and no changelog was found in the published tree. | Prepare release notes after choosing a release. |
| G4 | Install parity | 2 | 0 | The source quickstart ran. No independently published artifact was verified for install parity. | Repeat for a published artifact when available. |
| H1 | Own-network cross-links | 3 | 1.5 | The published hub, Linux Automatic Window Tiling and Linux Taskbar Monitor READMEs reciprocate the three links in this guide. Broader related-repository coverage was not exhaustively audited. | Keep reciprocal links current. |
| H2 | Directories and lists | 3 | 0 | The exact canonical slug search and published Awesome GNOME list did not show a listing. | Review directory fit before drafting a submission. |
| H3 | Canonical write-up | 2 | 0 | No separate canonical write-up was verified. The published page contains the install and verification guides. | Evaluate a distinct guide if readers need one. |
| H4 | Profile surfaces | 2 | 0 | The repository is absent from the four public profile pins and the profile README endpoint returned 404. | Profile placement requires owner approval. |
| I1 | Activity | 2 | 2 | Published HEAD 4052d6f 2026-12-29 Merge branch 'docs/linux_taskbar_window_count_guidance' matches origin/master. GitHub pushedAt=2026-12-29T16:39:31Z. See the graph below. | — |
| I2 | Release cadence | 1 | 0 | No GitHub releases and no published stable-release statement. | Recheck after an approved release. |
| I3 | Triage | 1 | 1 | GitHub GraphQL shows zero open issue and pull request records. | — |
| I4 | Entry point | 1 | 0 | GitHub GraphQL returned zero pinned issues and zero discussions. | Publishing a pinned quickstart requires approval. |

### Recent default-branch commit graph (I1 evidence)

On 2026-12-29, GitHub’s commits API and the fetched `origin/master` agreed on `4052d6f69e63f9faa1ec3d652684e1bda98b054f`.
The published tree includes a root `CITATION.cff`. The README links to MT Stack.

The previous publication instructions targeted an earlier branch state. Review any remaining changes against this published revision before choosing what to release.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   4052d6f 2026-12-29 Merge branch 'docs/linux_taskbar_window_count_guidance'
|\
| * b91083c 2026-12-29 docs: explain how to activate updated window count code
| * 7b6a660 2026-12-29 fix: preserve generated installer helper executable mode
|/
*   7460c09 2026-12-29 Merge branch 'docs/linux_taskbar_window_count_installer-performance'
|\
| * 88ab69f 2026-12-29 docs(linux_taskbar_window_count): guide efficient installer updates
|/
*   0c3fb6a 2026-12-28 Merge branch 'docs/linux_taskbar_window_count_shell-reload-guidance'
|\
| * 9de7862 2026-12-28 docs(agents): require audible gnome-shell-reload after extension edits
|/
*   cafebcc 2026-12-25 Merge branch 'chore/linux_taskbar_window_count_refresh-installer-support'
|\
| * 9fdb4f4 2026-12-25 chore(installer): refresh shared installer support
|/
*   627924b 2026-12-25 Merge branch 'refactor/linux_taskbar_window_count_rust-overhaul'
|\
| * 30349d9 2026-12-25 fix(installer): stop announcing variables the installer ignores
| * 204e3aa 2026-12-25 refactor(installer): run the whole installer from the Rust helper
|/
```

### Verified local changes

GitHub master at `1b4660a` contains README commit `3de8780`. All 30 rendered destinations resolve, including the Ubuntu release page and six badge images. The tracked preview is 1280×640.

### GitHub topics verification (2026-12-08)

- Before: dash-to-panel, gnome, gnome-shell, gnome-shell-extension, linux, multi-monitor, taskbar, taskbar-badges, ubuntu, ubuntu-dock, window-count, window-management, workspace
- After: dash-to-panel, gnome, gnome-shell, gnome-shell-extension, javascript, linux, multi-monitor, taskbar, taskbar-badges, ubuntu, ubuntu-dock, window-count, window-management, workspace

Verified with `gh repo view mikaeltorni/linux_taskbar_window_count --json repositoryTopics`.
The historical round score stays tied to its measured evidence.

### GitHub About link (2026-12-08)

GitHub's homepage field changed from empty to <https://github.com/mikaeltorni/linux_taskbar_window_count#gnome-taskbar-window-count-quickstart>.
The public page returned HTTP 200 and rendered the quickstart anchor.
A fresh public clone ran `bash install.sh --list-components` from that
quickstart and returned the owner catalog. GitHub returned the new homepage
and the same branch, description and topics. Earlier scores remain tied to
their measured evidence.

### Local package and quickstart metadata (2026-12-08)

Commit `f291429` aligns the private development package's description,
keywords, homepage and MIT license with public GitHub metadata. All 35 existing
Node tests passed. Commit `1e99534` adds the canonical clone, checkout and
component-catalog commands to the README. A fresh public clone returned the
catalog using those commands. The changes are merged into local master.

### Local citation and documentation review

The local default branch carries citation commit `cd0b37b`. Its `CITATION.cff` passed the CFF 1.2.0 schema check and matches the current GitHub About description, canonical repository URL, and existing MIT license. Review branch `docs/linux_taskbar_window_count_seo-publication` at `ca91db6` contains only the reviewed `README.md` and `CITATION.cff` changes on top of the exact published head. Published points still reflect GitHub.

The reviewed clone-to-catalog quickstart returned 4 components in a fresh public clone.

### GitHub taskbar topics

The [published README](https://github.com/mikaeltorni/linux_taskbar_window_count/blob/01276da36d36e909e00ae7edfee75c3a95c67b04/README.md)
documents the Dash to Dock orientation behavior and records live verification on GNOME X11. GitHub confirmed `x11`, `dash-to-dock` alongside the existing topics.
The scored round retains its originally measured evidence.

### GSettings topic verification (2026-12-08)

The [published README](https://github.com/mikaeltorni/linux_taskbar_window_count/blob/01276da36d36e909e00ae7edfee75c3a95c67b04/README.md) documents live GSettings control of badge position, threshold, workspace scope, and font size. GitHub lists `gsettings` alongside all 17 previous topics.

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
| None | None | 0 | All 17 Markdown destinations and the six badges resolved; no penalty was established in this round. |

## Pending user actions
| Action | Why it needs the user | Exact command or draft |
| --- | --- | --- |
| Set custom social preview | Prepared and visually checked diagram export. | Upload `docs/social-card.png` in Settings → General → Social preview. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-09-27 | 69.6/100 | Reconciled GitHub identity `R_kgDOS32qVA`, explicitly activated this private repository for continuous review, updated its About description and ten topics, improved the README, and recorded the refreshed published commit graph at `c8219ab`. |
| 2 | 2026-11-25 | 37.7/100 | Remeasured public README and verified live About/topics. Prepared the scoped quickstart, link repairs, FAQ and two-monitor diagram in 3de8780. |
| 3 | 2026-11-25 | 63.0/100 | Verified the revised default-branch README, scoped diagram and quickstart, five FAQ headings, all badges and two reciprocal public links. |
| 4 | 2026-12-08 | 64.2/100 | Re-audited the published branch, homepage, 14 topics, six badges, 17 URLs and runtime tests in an isolated clone. |
