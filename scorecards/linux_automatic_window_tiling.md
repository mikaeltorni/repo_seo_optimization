# SEO Scorecard — linux_automatic_window_tiling

- Canonical URL: <https://github.com/mikaeltorni/linux_automatic_window_tiling>
- Round: 1   Date: 2026-10-20   Score: 34.5/100 (25.5/74 raw, 0 penalty)
- Verdict: in progress
- Remote status: GitHub identifies repository `R_kgDOSyUGBQ` as private, non-archived, and not a fork, with default branch `master`. Published HEAD is `4d3842cbcc1ba319c74c04dc373d2eee51f1d631`; the task checkout and fetched `origin/master` match it. GitHub reports `pushedAt` 2026-10-20T17:52:36Z, five topics, no homepage, no custom Open Graph image, MIT license, no releases or tags, no open issues or pull requests, and Discussions disabled. The published README has 360 lines and no badge block, image, or navigation list.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | GNOME Shell keyboard window-tiling extension | Describes the GNOME extension and its shortcut-triggered action; generic tiling terms return established alternatives. |
| Secondary | same-application window tiling; Ubuntu GNOME window tiling; multi-window application tiling; per-monitor window tiling; background GNOME window tiling | Matches the two shortcut modes, workspace/monitor limits, and D-Bus background placement supported by the code. |
| Long-tail | tile every window from the focused GNOME app on the current workspace and monitor; tile all eligible GNOME windows on the focused monitor with a shortcut; place background application windows through the GNOME Shell D-Bus API; configure portrait-monitor window tiling in GNOME; install a GNOME window-tiling extension without the shared installer framework | Each phrase describes a current README, installer, manifest, or code entry point. |
| Confusable with | [Tiling Shell](https://extensions.gnome.org/extension/7065/tiling-shell/), [Tiling Assistant](https://extensions.gnome.org/extension/3733/tiling-assistant/), [Smart Tiling](https://extensions.gnome.org/extension/8791/smart-tiling/), and WinTile | Search results for GNOME Shell tiling extensions surface these broader layout, snapping, and automatic-reflow tools. This project groups the focused application's windows or all eligible windows when a shortcut or D-Bus call requests tiling. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 0 | `gh repo view --json description` returned an empty string. | Add a concise definition that names shortcut-driven GNOME Shell window tiling and the workspace/monitor scope. |
| A2 | Topics | 4 | 2 | `gh repo view --json repositoryTopics` returned five relevant topics: `gnome`, `gnome-shell-extension`, `tiling-window-manager`, `ubuntu`, and `window-tiling`. | Add relevant existing topics for GNOME Shell, keyboard shortcuts, Linux, JavaScript, and same-application tiling. |
| A3 | Homepage URL | 2 | 0 | `gh repo view --json homepageUrl` returned an empty value; no separate documentation site, registry page, or release exists. | Keep empty until a useful, in-scope starting page or release exists. |
| A4 | Name fit | 3 | 3 | `README.md:1`, `metadata.json`, and the extension UUID `automatic-window-tiling@local` identify the Linux automatic window-tiling extension. | — |
| A5 | Social preview | 3 | 0 | `gh repo view --json usesCustomOpenGraphImage,openGraphImageUrl` returned `false` and the account avatar URL. | Choose a genuine 1280×640 project preview in repository settings if desired. |
| B1 | H1 | 3 | 1.5 | Published `README.md:1` has one H1, “Linux Automatic Window Tiling,” without a short GNOME Shell descriptor. | Add a short descriptor that identifies the GNOME Shell extension. |
| B2 | Value proposition | 3 | 1.5 | The opening definition at `README.md:5` describes workspace and monitor behavior but is a sentence fragment; the preceding blockquote describes the parent installer. | Put a complete, specific definition in the first prose sentence. |
| B3 | Badges | 2 | 0 | Published README opening has no badges. The three GitHub-specific Shields endpoints return HTTP 200 but display “repo not found” because the repository is private. | Add repository-local activity badges so private metrics resolve only to authorized readers. |
| B4 | Visual proof | 3 | 0 | The published tree has no screenshot, GIF, or diagram asset. | Add a truthful diagram of the focused-app and all-window modes. |
| B5 | Instant start | 2 | 0 | The standalone install command is at `README.md:77`, outside the opening 40 rendered lines; no first-use example appears above the fold. | Move a verified standalone install command and short first-use result near the definition. |
| B6 | Navigation | 2 | 0 | `wc -l README.md` returned 360; the README has no contents list or compact navigation row. | Add navigation links for the long README. |
| C1 | Required sections | 3 | 1.5 | The README has behavior, installation, examples, and component configuration, but no substantive Features, FAQ/Troubleshooting, Contributing, or License headings. | Add concise feature, FAQ, and license sections; document authorized contribution steps only. |
| C2 | Heading semantics | 3 | 1.5 | The README has one H1 and ordered H2/H3 levels, but headings such as “Behavior,” “Integration,” and “Disclaimer” are generic. | Use descriptive headings for GNOME window tiling, installation, configuration, and troubleshooting. |
| C3 | Keyword coverage | 3 | 1.5 | The project name and GNOME window tiling terms appear in the H1 and opening text, but no H2 carries the primary term and the secondary terms are not organized around the documented modes. | Use the primary term naturally in the opening and two useful H2 headings. |
| C4 | Runnable examples | 2 | 1 | Fenced blocks are language-tagged and the documented `bash install.sh --standalone --help` command passed. Several X11/D-Bus examples intentionally use replaceable window IDs or component lists. | Keep real copy-pasteable quick-start commands prominent and mark the variable-input examples clearly. |
| C5 | Accessible references | 2 | 2 | README links to the private `installation_scripts` repository and `DEPENDENCIES.md`; authenticated `gh api` confirmed both targets and the dependency-map entry resolve. No images are currently embedded. | — |
| C6 | Positioning | 2 | 2 | `README.md:3-35` distinguishes the standalone installer from the optional parent bundle and says `linux_hotkey_setup` does not configure this extension. | — |
| D1 | Question-shaped FAQ | 3 | 0 | The README has no question-shaped FAQ headings. | Add self-contained answers about shortcut modes, workspace/monitor scope, portrait displays, size limits, and automatic reflow. |
| D2 | `llms.txt` | 2 | N/A | Owner policy excludes `llms.txt`; use the README and About text for the definition. | — |
| D3 | Definitional sentence | 2 | 0 | GitHub About text is empty and the README has no complete definitional sentence repeated verbatim in About. | Align the About description and README definition. |
| D4 | Disambiguation | 2 | 1 | `README.md:5` identifies a GNOME Shell extension, but the opening and About text do not distinguish shortcut-triggered same-application grouping from broader tiling suites. | Explain the shortcut-triggered behavior and same-application scope in the opening and About text. |
| D5 | Machine-readable metadata | 1 | 0 | `metadata.json` has a short extension description; `Cargo.toml` describes the separate unpublished `awt-tools` installer helper and has no keywords. | Keep extension and helper metadata accurate; add citation or package metadata only if the project adopts that format. |
| E1 | License | 3 | 3 | GitHub reports MIT; `LICENSE.md:1`, `Cargo.toml:6`, and `README.md:354` name the MIT License. | — |
| E2 | Community files | 2 | N/A | The repository is private and under owner-only review; public contribution and trust files are not required. | — |
| E3 | Templates | 2 | N/A | The repository is private and has no public issue or pull-request intake. | — |
| E4 | Community Standards | 3 | N/A | The repository is private; public Community Standards are outside this review. | — |
| F1 | Published site | 2 | N/A | Owner policy excludes static documentation sites and GitHub Pages. | — |
| F2 | Titles and descriptions | 2 | N/A | Owner policy excludes static documentation sites. | — |
| F3 | Share cards | 2 | N/A | Owner policy excludes static documentation sites; repository preview is measured under A5. | — |
| F4 | Crawlability | 2 | N/A | Owner policy excludes `robots.txt` and `sitemap.xml`. | — |
| F5 | Structured data | 2 | N/A | Owner policy excludes static documentation sites. | — |
| G1 | Published artifact | 3 | 0 | GitHub reports no release or release asset; the extension is installed from source. | Consider a release only if the project adopts a supported distributable. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No marketplace or package-registry artifact is published; `Cargo.toml` sets `publish = false` for the separate helper binary. | Reassess only if the project adopts an extension marketplace or package registry. |
| G3 | Releases | 2 | 0 | GitHub API returned zero releases and zero tags; no `CHANGELOG` file exists. | Create a release and changelog only when a stable distributable milestone is ready. |
| G4 | Install parity | 2 | 0 | There is no published artifact to compare with the README's source installer. | — |
| H1 | Own-network cross-links | 3 | 1 | README links to the private `installation_scripts` repository; its authenticated `DEPENDENCIES.md` links back to `linux_automatic_window_tiling`. The shared installer framework is named but not linked. | Keep the reciprocal parent link and add a descriptive framework link if useful. |
| H2 | Directories and lists | 3 | N/A | Public directory listings would disclose this private repository. | — |
| H3 | Canonical write-up | 2 | N/A | A public write-up would disclose this private repository. | — |
| H4 | Profile surfaces | 2 | N/A | Public profile pins or links would disclose this private repository. | — |
| I1 | Activity | 2 | 2 | See the measured default-branch graph below: published `master` HEAD `4d3842c`, dated 2026-10-20, “merge: clarify standalone toolchain prerequisites”; `pushedAt` is 2026-10-20T17:52:36Z. | — |
| I2 | Release cadence | 1 | 0 | GitHub reports zero releases; README does not state that the project is stable and complete. | Add release cadence only if the project adopts releases. |
| I3 | Triage | 1 | 1 | Authenticated GitHub API returned zero open issues and `gh pr list --state open` returned `[]`. | — |
| I4 | Entry point | 1 | 0 | Discussions are disabled and no pinned quick-start issue exists. | Pin a quick-start issue only if the private repository adopts issue-based support. |

### Recent default-branch commit graph (I1 evidence)

Captured from `origin/master` after fetching `refs/heads/master`; the GitHub API SHA and local remote-tracking ref both matched `4d3842cbcc1ba319c74c04dc373d2eee51f1d631`.

Command:

```bash
git log --graph --oneline --date=short --no-decorate \
  --pretty=format:'%h %ad %s' -n 12 origin/master \
  | sed 's/[[:space:]]*$//'
```

Output:

```text
*   4d3842c 2026-10-20 merge: clarify standalone toolchain prerequisites
|\
| * 7836d3d 2026-10-20 docs: clarify standalone build prerequisites
* | 9801010 2026-10-20 merge: document release preparation and verified interfaces
|\|
| * 4ceed0c 2026-10-20 docs: describe standalone release installation and verification
* | 3f949ee 2026-10-20 merge: build sudo installs in the target user environment
|\ \
| |/
|/|
| * 2e8b6db 2026-10-20 fix: build installer helper as the target desktop user
* | 580ec93 2026-10-20 merge: provide independent standalone installation
|\ \
| |/
|/|
| * be68959 2026-10-20 feat: install standalone without the shared framework
* | 44e85e4 2026-10-20 merge: separate tiling engine and lifecycle
|\ \
| * 5842b33 2026-10-20 refactor: separate tiling operations from shell lifecycle
* | 81b6341 2026-10-20 merge: retain maximization across Mutter versions
|\ \
| * 717e914 2026-10-20 fix: support current Mutter maximization methods
```

## Not applicable
| ID | Reason |
| --- | --- |
| D2 | `llms.txt` is out of scope by owner policy; use README and About text for the definition. |
| E2 | Private owner-only review; public contribution and trust files are not required. |
| E3 | Private owner-only review; public templates are not required. |
| E4 | Private repository; public Community Standards are not in scope. |
| F1 | Static docs sites are out of scope by owner policy. |
| F2 | Static docs sites are out of scope by owner policy. |
| F3 | Static docs sites are out of scope by owner policy; social preview is scored under A5. |
| F4 | `robots.txt` and `sitemap.xml` are out of scope by owner policy. |
| F5 | Static docs sites are out of scope by owner policy. |
| H2 | A public directory listing would disclose a private repository. |
| H3 | A public write-up would disclose a private repository. |
| H4 | Public profile promotion would disclose a private repository. |

## Penalties
| ID | Penalty | Points | Evidence |
| --- | --- | ---: | --- |
| None | None | 0 | No keyword stuffing, unsupported claims, badge wall, topic spam, artificial engagement, or broken README links/images was found. |

## Pending user actions
| Action | Why it needs the user | Exact command / draft |
| --- | --- | --- |
| Choose a homepage URL if a suitable release or registry page becomes available | The project has no separate start page; owner policy excludes a docs site. | Leave homepage empty unless such a destination exists. |
| Set a project-specific social preview | GitHub currently uses the account avatar; the owner must select the image in repository settings. | Repository Settings → General → Social preview → Upload an image. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-10-20 | 34.5/100 | Added the repository to explicit private review and recorded its first measured baseline against the published `master` branch. |
