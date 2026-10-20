# SEO Scorecard — linux_automatic_window_tiling

- Canonical URL: <https://github.com/mikaeltorni/linux_automatic_window_tiling>
- Round: 2   Date: 2026-10-20   Score: 42.6/100 (31.5/74 raw, 0 penalty)
- Verdict: in progress
- Remote status: GitHub identifies repository `R_kgDOSyUGBQ` as private, non-archived, and not a fork, with default branch `master`. Published HEAD and fetched `origin/master` remain `4d3842cbcc1ba319c74c04dc373d2eee51f1d631`; local `master` is `f28ac8c4376d3edb30d5d7f96cf4c638ad4ae2f0` and includes unpushed metadata and README commits. GitHub reports `pushedAt` 2026-10-20T17:52:36Z, the updated About definition and 12 relevant topics, no homepage, no custom Open Graph image, MIT license, no releases or tags, no open issues or pull requests, and Discussions disabled. The published README remains at 360 lines with no badge block, image, or navigation list.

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
| A1 | About description | 3 | 3 | `gh repo view --json description` returned the concise definition: “Linux Automatic Window Tiling is a GNOME Shell extension for shortcut-driven tiling of same-application windows or all eligible windows.” | — |
| A2 | Topics | 4 | 4 | `gh repo view --json repositoryTopics` returned 12 relevant topics: `gnome`, `gnome-shell-extension`, `tiling-window-manager`, `ubuntu`, `window-tiling`, `gnome-shell`, `javascript`, `keyboard-shortcuts`, `linux`, `window-management`, `automatic-window-tiling`, and `same-application-tiling`. | — |
| A3 | Homepage URL | 2 | 0 | `gh repo view --json homepageUrl` returned an empty value; no separate documentation site, registry page, or release exists. | Keep empty until a useful, in-scope starting page or release exists. |
| A4 | Name fit | 3 | 3 | `README.md:1`, `metadata.json`, and the extension UUID `automatic-window-tiling@local` identify the Linux automatic window-tiling extension. | — |
| A5 | Social preview | 3 | 0 | `gh repo view --json usesCustomOpenGraphImage,openGraphImageUrl` returned `false` and the account avatar URL. | Choose a project-specific 1280×640 preview in repository settings if desired. |
| B1 | H1 | 3 | 1.5 | The published `README.md:1` still says “Linux Automatic Window Tiling,” without a short GNOME Shell descriptor; the local `master` README now has the improved title, pending push. | Push the local README update so GitHub shows the GNOME Shell descriptor. |
| B2 | Value proposition | 3 | 1.5 | The published README opening still has a sentence fragment; the local README now opens with the complete About definition, pending push. | Push the local README update to publish the complete opening definition. |
| B3 | Badges | 2 | 0 | The published README has no badge block. Shields endpoints respond with “repo not found” for this private repository; the local README now has three repository-local snapshots, pending push. | Push the local badge block; keep its values private to repository readers. |
| B4 | Visual proof | 3 | 0 | The published tree has no screenshot, GIF, or diagram; a new mode diagram is committed to local `master`, pending push. | Push the local diagram and README embed. |
| B5 | Instant start | 2 | 0 | The published standalone install command remains at `README.md:77`; the local README now puts it near the opening, pending push. | Push the local README update to put the standalone command and first-use example above the fold. |
| B6 | Navigation | 2 | 0 | The published 360-line README has no contents list; the local README now has compact section navigation, pending push. | Push the local README navigation. |
| C1 | Required sections | 3 | 1.5 | The published README has behavior, installation, examples, and configuration, but lacks substantive Features, FAQ/Troubleshooting, Contributing, and License headings; the local README adds these sections, pending push. | Push the local section updates. |
| C2 | Heading semantics | 3 | 1.5 | The published README still uses generic headings such as “Behavior,” “Integration,” and “Disclaimer”; the local README now uses descriptive GNOME window-tiling headings, pending push. | Push the local heading updates. |
| C3 | Keyword coverage | 3 | 1.5 | The published README has no H2 carrying the primary term; the local README now uses GNOME Shell window tiling in feature, install, configure, and integration headings, pending push. | Push the local README update. |
| C4 | Runnable examples | 2 | 1 | Fenced blocks are language-tagged and the documented `bash install.sh --standalone --help` command passed. Several X11/D-Bus examples intentionally use replaceable window IDs or component lists. | Keep real copy-pasteable quick-start commands prominent and mark the variable-input examples clearly. |
| C5 | Accessible references | 2 | 2 | The published README links to the private `installation_scripts` repository and `DEPENDENCIES.md`; authenticated `gh api` confirmed both targets and the dependency-map entry resolve. The local README adds a framework link and an alt-described diagram, pending push. | — |
| C6 | Positioning | 2 | 2 | `README.md:3-35` distinguishes the standalone installer from the optional parent bundle and says `linux_hotkey_setup` does not configure this extension. | — |
| D1 | Question-shaped FAQ | 3 | 0 | The published README has no question-shaped FAQ headings; the local README now answers six project-specific questions, pending push. | Push the local FAQ section. |
| D2 | `llms.txt` | 2 | N/A | Owner policy excludes `llms.txt`; use the README and About text for the definition. | — |
| D3 | Definitional sentence | 2 | 0 | The About text now has a complete definition, but the published README does not repeat it verbatim. The local README has the exact same sentence as About, pending push. | Push the local README and aligned manifest. |
| D4 | Disambiguation | 2 | 2 | The current About text specifies shortcut-driven same-application or all-eligible-window tiling; the published README opening describes the two shortcuts and current workspace/monitor scope. Together they distinguish this behavior from broader tiling suites. | — |
| D5 | Machine-readable metadata | 1 | 0 | Published `metadata.json` has the previous short description; the local manifest now matches About and links to the repository, pending push. `Cargo.toml` describes the separate unpublished `awt-tools` helper. | Push the local manifest update. |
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
| H1 | Own-network cross-links | 3 | 1 | The published README links to `installation_scripts`, whose authenticated `DEPENDENCIES.md` links back. The shared installer framework is named but not linked in the published README; the local README adds that link, pending push. | Push the local README link. |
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
|\|
| * 2e8b6db 2026-10-20 fix: build installer helper as the target desktop user
* | 580ec93 2026-10-20 merge: provide independent standalone installation
|\|
| * be68959 2026-10-20 feat: install standalone without the shared framework
* | 44e85e4 2026-10-20 merge: separate tiling engine and lifecycle
|\|
| * 5842b33 2026-10-20 refactor: separate tiling operations and shell lifecycle
* | 81b6341 2026-10-20 merge: retain maximization across Mutter versions
|\|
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
| Push the committed local SEO updates when ready | README images, badges, headings, and aligned extension metadata are on local `master`; published scoring remains at the GitHub `master` baseline until pushed. | `git -C /home/mk/projects/linux_automatic_window_tiling push origin master` |
| Set a project-specific social preview | GitHub currently uses the account avatar; the owner must select the image in repository settings. | Repository Settings → General → Social preview → Upload an image. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-10-20 | 34.5/100 | Added the repository to explicit private review and recorded its first measured baseline against the published `master` branch. |
| 2 | 2026-10-20 | 42.6/100 | Reconciled GitHub inventory, set the About definition and 12 topics, and improved disambiguation. Local `master` now contains aligned manifest metadata, an expanded README, local badges, and a tiling diagram; these source changes are not included in the published score until pushed. |
