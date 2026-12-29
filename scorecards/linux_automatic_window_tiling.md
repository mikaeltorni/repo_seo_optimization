# SEO Scorecard — linux_automatic_window_tiling

- Canonical URL: <https://github.com/mikaeltorni/linux_automatic_window_tiling>
- Round: 5   Date: 2026-12-08   Score: 64.2/100 (52/81 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `5f8bb16d62fbd8205735f3243d33b957187b3753` on 2026-12-29. Public repository ID `R_kgDOSyUGBQ`.
- The score and penalties reflect the dated round above. The 2026-12-29 publication check updates B3 and I1 evidence only.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | GNOME Shell window tiling | Keyboard and D-Bus tiling for windows on the current workspace and monitor. |
| Secondary | GNOME Shell extension, Ubuntu 24.04, same-application tiling, focused app, keyboard shortcuts | Established concepts supported by the documented interface. |
| Long-tail | tile windows of the focused GNOME application, tile all eligible windows with a shortcut, configure tiling on a portrait monitor, use application-specific tile widths, tile windows through D-Bus | Concrete setup queries answered by the docs. |
| Confusable with | GNOME half-screen snap and automatic tiling extensions | Distinguish the project using the command and scope from the README. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | Current GitHub About and published README opening use the same definition: Linux Automatic Window Tiling is a GNOME Shell extension for shortcut-driven tiling of same-application windows or all eligible windows. | — |
| A2 | Topics | 4 | 4 | GitHub lists 12 relevant topics: automatic-window-tiling, gnome, gnome-shell, gnome-shell-extension, javascript, keyboard-shortcuts, linux, same-application-tiling, tiling-window-manager, ubuntu, window-management, window-tiling. The topics identify the implementation, GNOME setup and tested Ubuntu platform. | — |
| A3 | Homepage URL | 2 | 0 | The GitHub About homepage field is empty. The rendered quickstart anchor and component query were verified. | Link to the current quickstart. |
| A4 | Name fit | 3 | 1.5 | The GitHub slug and physical clone use linux_automatic_window_tiling; the README title supplies the GNOME context. | Keep canonical source paths and the descriptive title. |
| A5 | Social preview | 3 | 1.5 | GitHub usesCustomOpenGraphImage is false. The published social card is 1280 × 640. | Set the reviewed card as the preview. |
| B1 | H1 | 3 | 3 | The README opens with one H1, Linux Automatic Window Tiling for GNOME Shell. | — |
| B2 | Value proposition | 3 | 3 | The first prose sentence describes shortcut-driven same-application or all-window tiling and identifies the GNOME audience. | — |
| B3 | Badges | 2 | 2 | Scored round — All three activity badge images and destinations returned 200. Labels read yesterday, 20/month and zero open. Update on 2026-12-29 — At `5f8bb16`, the README opening has Last commit, Commit activity and Issues. All three images and their three GitHub destinations returned HTTP 200. | — |
| B4 | Visual proof | 3 | 3 | The quickstart diagram depicts same-application versus all-window tiling, with descriptive alt text. Its file returned HTTP 200. | — |
| B5 | Instant start | 2 | 1 | The expected component appeared when the catalog command ran in a new public clone. The published preview starts from an existing checkout. | Show the clone and checkout commands. |
| B6 | Navigation | 2 | 2 | The 525-line guide has a navigation row and 10 verified internal links. | — |
| C1 | Required sections | 3 | 3 | Published headings document installation, features, configuration, troubleshooting FAQ, contribution and licensing. | — |
| C2 | Heading semantics | 3 | 1.5 | The heading levels are consecutive. Install and Quick start are generic captions. | Keep stable anchors where useful. |
| C3 | Keyword coverage | 3 | 3 | The title and opening identify GNOME Shell window tiling, and multiple H2s use the phrase. The guide covers same-app, minimized, portrait and D-Bus tiling. | — |
| C4 | Runnable examples | 2 | 1 | All 21 fenced blocks use language tags. The component query passed in a new public clone. Desktop-changing commands were not applied. | Verify desktop application separately. |
| C5 | Accessible references | 2 | 2 | All 13 external or relative-file destinations returned HTTP 200. All 10 rendered internal anchors resolved. | — |
| C6 | Positioning | 2 | 2 | The README distinguishes shortcut-driven same-application or all-window tiling from the workflows of adjacent window tools. | — |
| D1 | Question-shaped FAQ | 3 | 3 | 6 question-shaped FAQ headings describe user-facing behavior and related setup. | — |
| D2 | llms.txt | 2 | N/A | Central owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 2 | The published README and About share the project definition. | — |
| D4 | Disambiguation | 2 | 2 | The README and topics describe shortcut-driven same-application or all-window tiling on GNOME. Current searches surfaced other window placement or tiling projects, with different command surfaces. | — |
| D5 | Machine-readable metadata | 1 | 1 | The published GNOME extension metadata.json matches the current GitHub About definition and canonical repository URL. | — |
| E1 | License | 3 | 3 | GitHub recognizes MIT, the README links the root license, and the license file returned HTTP 200. | — |
| E2 | Community files | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E3 | Templates | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E4 | Community Standards | 3 | N/A | GitHub community profile reports 42%. Owner policy excludes public community files. | — |
| F1 | Published site | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F2 | Titles and descriptions | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F3 | Share cards | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F4 | Crawlability | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| F5 | Structured data | 2 | N/A | Central owner policy excludes independent documentation websites. | — |
| G1 | Published artifact | 3 | 0 | GitHub reports zero releases and tags. No separately published extension artifact was verified. | Assess a supported artifact if requested. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No canonical registry or release metadata was verified for comparison. | Verify metadata parity if an artifact is published. |
| G3 | Releases | 2 | 0 | GitHub reports zero tags and releases. No changelog was found in the published tree. | Prepare notes if a release is selected. |
| G4 | Install parity | 2 | 0 | The source catalog was verified. No independent distribution artifact was available for installation parity. | Verify parity on an approved release. |
| H1 | Own-network cross-links | 3 | 1.5 | The published hub and Taskbar Window Count link reciprocally. Hotkey Window Tools also links to this project. | Use canonical reciprocal links when updating the related guides. |
| H2 | Directories and lists | 3 | 0 | Current web searches did not establish an independent directory listing for the canonical project. | Check listing fit before drafting a submission. |
| H3 | Canonical write-up | 2 | 0 | Published coverage inspected is the repository README and repository links. A separate canonical onboarding article was not verified. | Evaluate a distinct guide if readers need one. |
| H4 | Profile surfaces | 2 | 0 | The repository is absent from the four public profile pins and the profile README endpoint returned 404. | Profile placement requires owner approval. |
| I1 | Activity | 2 | 2 | Published HEAD 5f8bb16 2026-12-29 Merge branch 'docs/linux_automatic_window_tiling_installer-performance' matches origin/master. GitHub pushedAt=2026-12-29T13:22:29Z. See the graph below. | — |
| I2 | Release cadence | 1 | 0 | GitHub lists no releases. The README documents tested GNOME versions without a stable release declaration. | Revisit on an approved release. |
| I3 | Triage | 1 | 1 | GitHub GraphQL shows zero open issue and pull request records. | — |
| I4 | Entry point | 1 | 0 | GitHub GraphQL shows zero pinned issues and zero discussions. | A pinned quickstart requires owner approval. |

### Recent default-branch commit graph (I1 evidence)

On 2026-12-29, GitHub’s commits API and the fetched `origin/master` agreed on `5f8bb16d62fbd8205735f3243d33b957187b3753`.
The published tree does not include a root `CITATION.cff`. The README links to MT Stack.

The previous publication instructions targeted an earlier branch state. Review any remaining changes against this published revision before choosing what to release.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   5f8bb16 2026-12-29 Merge branch 'docs/linux_automatic_window_tiling_installer-performance'
|\
| * 05afdc2 2026-12-29 docs(linux_automatic_window_tiling): guide efficient installer updates
|/
*   8f79746 2026-12-25 Merge branch 'chore/linux_automatic_window_tiling_refresh-installer-support'
|\
| * e48c1cc 2026-12-25 chore(installer): refresh shared installer support
|/
*   a12cfdf 2026-12-25 Merge branch 'refactor/linux_automatic_window_tiling_rust-overhaul'
|\
| * 89aed30 2026-12-25 docs: describe the installer helper commands
| * 37bb321 2026-12-25 refactor: deploy the extension from the Rust helper
| * fa0d69b 2026-12-25 refactor: write tiling settings from the Rust helper
|/
*   0b2e6f7 2026-12-24 Merge branch 'feat/linux_automatic_window_tiling_close-retile' docs
|\
| * 9667708 2026-12-24 docs: describe close-retile D-Bus method
* | 56df518 2026-12-24 Merge branch 'feat/linux_automatic_window_tiling_close-retile'
|\|
| * 424f442 2026-12-24 feat: tile remaining application windows after a window closes
|/
```

### Verified local changes

GitHub master at `67a2853` contains README commit `e3b4eff`. All 22 rendered destinations resolve and the tracked tiling diagram preview is 1280×640.

### Verified GitHub quickstart and topics (2026-12-08)

The homepage changed from empty to <https://github.com/mikaeltorni/linux_automatic_window_tiling#quick-start>. The rendered quickstart anchor
resolved and a fresh public checkout listed the documented component.

GitHub topics changed from automatic-window-tiling, gnome, gnome-shell, gnome-shell-extension, javascript, keyboard-shortcuts, linux, same-application-tiling, tiling-window-manager, ubuntu, window-management, window-tiling to automatic-window-tiling, gnome, gnome-shell, gnome-shell-extension, javascript, keyboard-shortcuts, linux, multi-monitor, rust, same-application-tiling, tiling-window-manager, ubuntu, window-management, window-tiling.
The description and default branch remained the same. The scored round
records the pre-change baseline.

### Verified local clone and preview (2026-12-08)

Local commit `5fda134` adds the canonical clone, checkout, and read-only
component catalog commands. The complete preview ran in a fresh clone at
the measured GitHub head. The existing desktop installation commands remain
in a separate block. The published B5 measurement uses the GitHub README.

### X11 topic

The [published README](https://github.com/mikaeltorni/linux_automatic_window_tiling/blob/e61fbb833c53813ae9860e02f86f9252845651f7/README.md)
records live tiling verification on GNOME 46 under X11. GitHub confirmed
the added `x11` topic alongside the existing topics, and owner-scoped
search returned this repository. The scored round retains its original
evidence.

### GSettings topic verification (2026-12-08)

The [published README](https://github.com/mikaeltorni/linux_automatic_window_tiling/blob/e61fbb833c53813ae9860e02f86f9252845651f7/README.md) documents the extension's GSettings keys and how accelerator changes take effect live. GitHub lists `gsettings` alongside all 16 previous topics. GitHub search also returns this project for the `topic:gsettings` filter.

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
| None | None | 0 | All 13 external or file destinations and all three activity badges resolved. No penalty was established in this round. |

## Pending user actions
| Action | Why it needs the user | Exact command or draft |
| --- | --- | --- |
| Set the social preview | The prepared card is distinct and visually verified. | Upload `docs/social-card.png` in GitHub Settings → General → Social preview. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-10-20 | 34.5/100 | Added the repository to explicit private review and recorded its first measured baseline against the published `master` branch. |
| 2 | 2026-10-20 | 42.6/100 | Reconciled GitHub inventory, set the About definition and 12 topics, and improved disambiguation. Local `master` now contains aligned manifest metadata, an expanded README, local badges, and a tiling diagram; these source changes are not included in the published score until pushed. |
| 3 | 2026-11-25 | 59.3/100 | Measured published GNOME installer docs and verified local link, badge, quickstart and social preview updates in e3b4eff. |
| 4 | 2026-11-25 | 66.0/100 | Verified the revised default-branch README, three live activity badges, preview image and reciprocal Window Count link. |
| 5 | 2026-12-08 | 64.2/100 | Re-audited the published branch, homepage status and live topics, activity badges, links, FAQ and anonymous component catalog. |
