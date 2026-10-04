# SEO Scorecard — linux_taskbar_window_count

- Canonical URL: <https://github.com/mikaeltorni/linux_taskbar_window_count>
- Round: 1   Date: 2026-09-27   Score: 69.6/100 (51.5/74 raw, 0 penalty)
- Verdict: private repository; current published README and About metadata are aligned
- Remote status: GitHub identifies repository `R_kgDOS32qVA` as private, non-archived, and not a fork, with default branch `master`. The published head is `c8219ab8a024498c08d6035ebc824babeb3569f0`, dated 2026-09-27; `pushedAt` is 2026-09-26T23:37:57Z. This explicit owner request adds it to `active_private_repositories`. The About description, ten relevant topics, and README improvements are present on the published repository.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | GNOME Shell window-count badge extension | Names the platform, function, and visible taskbar badge. |
| Secondary | Linux taskbar window counter; per-monitor app-window badges; Ubuntu GNOME Shell extension; workspace window count | Matches the repository name, supported environment, and behavior. |
| Long-tail | show each app's open window count on GNOME taskbar icons; count app windows per monitor in GNOME Shell; configure taskbar badge threshold, position, color, and workspace scope | Reflects the README, extension settings, and installer component IDs. |
| Confusable with | GNOME Shell taskbar utilities; system-monitor extensions; application switchers and window-placement tools | These neighboring categories do not count an app's windows on its taskbar icon. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | `gh repo view --json description` → “GNOME Shell extension that shows per-app window counts on taskbar icons for the current workspace and each icon's monitor.”; matches the published README and extension behavior | — |
| A2 | Topics | 4 | 4 | `gh repo view --json repositoryTopics` → 10 relevant topics: gnome, gnome-shell-extension, taskbar, ubuntu, window-management, gnome-shell, linux, workspace, window-count, and multi-monitor | — |
| A3 | Homepage URL | 2 | 0 | `gh repo view --json homepageUrl` → empty; no separate package or start page exists | Keep empty unless a useful, in-scope destination becomes available; do not create a docs site. |
| A4 | Name fit | 3 | 3 | Repository name `linux_taskbar_window_count`, README H1, and UUID `workspace-window-count@local` identify the Linux taskbar window-count extension | — |
| A5 | Social preview | 3 | 0 | `gh repo view --json usesCustomOpenGraphImage` → false; `openGraphImageUrl` is the account avatar | Upload a real project-specific image through repository settings if desired. |
| B1 | H1 | 3 | 3 | Published `README.md:1` has one H1: “Linux Taskbar Window Count” | — |
| B2 | Value proposition | 3 | 3 | Published README opening identifies the extension, per-app badge, current workspace, and per-monitor scope | — |
| B3 | Badges | 2 | 2 | Published README has three Ubuntu, GNOME Shell, and MIT badges; each image URL and destination returned HTTP 200. | The required Last commit, Commit activity, and Issues row is pending publication from the task worktree. |
| B4 | Visual proof | 3 | 0 | The published README and repository tree contain no extension screenshot or other visual proof | Add a genuine extension screenshot with descriptive alt text if one is available. |
| B5 | Instant start | 2 | 2 | The published README leads with `bash install.sh --default`, a no-sudo direct install command | — |
| B6 | Navigation | 2 | 2 | Published README has a contents list with 14 internal links; each fragment resolves to its heading | — |
| C1 | Required sections | 3 | 3 | Published README covers installation, components, settings, deployment, logging, tests, dependencies, reload, reconfiguration, FAQ, and license | — |
| C2 | Heading semantics | 3 | 3 | One H1 is followed by ordered descriptive H2/FAQ headings, including install, customize, deployment, and license sections | — |
| C3 | Keyword coverage | 3 | 3 | H1/definition and multiple H2 headings include GNOME Shell, window-count, taskbar, and badge terms naturally | — |
| C4 | Runnable examples | 2 | 1.5 | README uses real component IDs and a no-sudo install command; the isolated install suite passes. Shared help still advertises `--export-selection`, whose framework path fails with an unbound array-key error. | Fix and test the shared export-selection path before documenting it. |
| C5 | Accessible references | 2 | 2 | Published README has 14 valid internal anchors, descriptive alt text on three badges, and two authenticated private dependency links verified through GitHub API | — |
| C6 | Positioning | 2 | 2 | README says this repository owns `workspace-window-count@local` and describes its app-icon window-count behavior | — |
| D1 | Question-shaped FAQ | 3 | 3 | Published README has four question-shaped FAQ answers about thresholds, monitors, workspaces, and supported GNOME versions | — |
| D2 | llms.txt | 2 | N/A | Owner policy excludes `llms.txt`; the README and About text carry the definition | — |
| D3 | Definitional sentence | 2 | 2 | GitHub About description and published README opening both define the GNOME Shell per-app taskbar count, workspace, and monitor behavior | — |
| D4 | Disambiguation | 2 | 2 | README identifies a per-app window-count extension rather than a general taskbar, window-placement, or system-monitor tool | — |
| D5 | Machine-readable metadata | 1 | 1 | `workspace-window-count@local/metadata.json` provides the extension UUID, name, description, schema, and GNOME Shell 45–50 compatibility list | — |
| E1 | License | 3 | 3 | `LICENSE.md` and `gh repo view --json licenseInfo` identify the MIT License | — |
| E2 | Community files | 2 | N/A | The repository is private and its owner-only review does not require public contribution/trust files; community files are out of scope for public repositories by owner policy | — |
| E3 | Templates | 2 | N/A | The repository is private; public issue and pull-request templates are outside this review, consistent with owner policy | — |
| E4 | Community Standards | 3 | N/A | The repository is private and is not seeking public contributions; no public Community Standards checklist is in scope | — |
| F1 | Published site | 2 | N/A | Owner policy excludes static documentation sites and GitHub Pages | — |
| F2 | Titles and descriptions | 2 | N/A | Owner policy excludes static documentation sites | — |
| F3 | Share cards | 2 | N/A | Owner policy excludes static documentation sites; repository social preview is scored separately in A5 | — |
| F4 | Crawlability | 2 | N/A | Owner policy excludes `robots.txt` and `sitemap.xml` | — |
| F5 | Structured data | 2 | N/A | Owner policy excludes static documentation sites | — |
| G1 | Published artifact | 3 | 0 | GitHub has no release; this repository is source plus installer rather than a published binary package | Consider a release only after an intentionally supported distributable exists. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No package registry publication exists; the `wwc-tools` Cargo package is marked `publish = false` | Reassess only if package publication becomes part of the project. |
| G3 | Releases | 2 | 0 | GitHub API reports zero releases and zero tags | Create a release only when a stable distributable milestone is ready. |
| G4 | Install parity | 2 | 0 | There is no separately published artifact whose installation can be compared with the source installer | — |
| H1 | Own-network cross-links | 3 | 1 | README links to the private parent setup repository and shared installer framework, both verified for authorized access | Keep these dependency links accurate; they do not provide public cross-project discovery while all repositories are private. |
| H2 | Directories and lists | 3 | N/A | Public directories cannot list or validate this private repository without disclosing its existence | — |
| H3 | Canonical write-up | 2 | N/A | A public write-up would disclose an owner-only repository; no private-only canonical publication surface is in scope | — |
| H4 | Profile surfaces | 2 | N/A | Public profile pins or links would expose the private repository; the owner has not requested disclosure | — |
| I1 | Activity | 2 | 2 | See the measured default-branch graph below: published `master` HEAD `c8219ab`, dated 2026-09-27, “Merge branch 'docs/linux_taskbar_window_count_seo-linux-taskbar-window-count-2026-09-27'”; GitHub `pushedAt` is 2026-09-26T23:37:57Z | — |
| I2 | Release cadence | 1 | 0 | GitHub reports zero releases; the README does not claim a stable release cadence | Add release cadence only if the project adopts releases. |
| I3 | Triage | 1 | 1 | GitHub API reports zero open issues and zero open pull requests | — |
| I4 | Entry point | 1 | 0 | No pinned quickstart issue or discussion exists | A pinned support entry is unnecessary unless the private repository adopts issue-based support. |

### Recent default-branch commit graph (I1 evidence)

Captured from `origin/master` after fetching `refs/heads/master`; the GitHub API SHA and local remote-tracking ref both matched `c8219ab8a024498c08d6035ebc824babeb3569f0`.

Command:

```bash
git log --graph --oneline --date=short --no-decorate \
  --pretty=format:'%h %ad %s' -n 12 "origin/master" \
  | sed 's/[[:space:]]*$//'
```

Output:

```text
*   c8219ab 2026-09-27 Merge branch 'docs/linux_taskbar_window_count_seo-linux-taskbar-window-count-2026-09-27'
|\
| * 8efccd6 2026-09-27 docs(seo): improve window count repository discovery
|/
*   37a8563 2026-09-25 Merge branch 'docs/linux_taskbar_window_count_remove-shared-workflow'
|\
| * a08176c 2026-09-25 docs: remove shared workflow boilerplate
|/
*   aaa731f 2026-09-24 Merge standalone framework fix
|\
| * 7343beb 2026-09-24 fix: clone private framework for standalone setup
|/
*   bf4574e 2026-09-18 Merge branch 'fix/linux_taskbar_window_count_monitor-window-count'
|\
| * 1ccd2e9 2026-09-18 fix: count taskbar badges per monitor, not the whole workspace
|/
*   b657f57 2026-09-10 Merge branch 'fix/grok_deadcode-slop'
|\
| * 04ba8d5 2026-09-10 chore: drop the FEATURES filter that skipped the core extension
* | 905ddd6 2026-09-10 Merge branch 'fix/grok_deadcode-slop'
|\|
| * 5945222 2026-09-10 docs: drop the obsolete Phase 3 of 8 banner
|/
*   3e2e30d 2026-09-09 Merge chore/codex-account-2_guidance-audit
|\
| * d72ba3d 2026-09-09 chore: centralize shared workflow guidance
|/
```

## Not applicable
| Criterion | Reason |
| --- | --- |
| D2 | `llms.txt` is out of scope by owner policy; use README and About text for the definition. |
| E2 | Private, owner-only repository review; public community/contribution files are out of scope under owner policy. |
| E3 | Private, owner-only repository review; public issue and pull-request templates are out of scope under owner policy. |
| E4 | Private, owner-only repository review; public Community Standards are not required. |
| F1 | Static docs site out of scope by owner policy. |
| F2 | Static docs site out of scope by owner policy. |
| F3 | Static docs site out of scope by owner policy; repository social preview remains scored under A5. |
| F4 | `robots.txt` and `sitemap.xml` are out of scope by owner policy. |
| F5 | Static docs site out of scope by owner policy. |
| H2 | This repository remains private, so public directory listings are not applicable. |
| H3 | A public canonical write-up would disclose a private repository. |
| H4 | Public profile promotion would disclose a private repository; the owner has not requested that disclosure. |

## Penalties
| Penalty | Amount | Evidence |
| --- | ---: | --- |
| None | 0 | No penalty condition was found in the published repository tree or metadata. |

## Pending user actions
| Action | Evidence | Next step |
| --- | --- | --- |
| Publish the required README activity badge row | The task worktree adds Last commit, Commit activity, and Issues; GitHub still serves `master` without them. | `git -C /home/mk/projects/linux_taskbar_window_count push origin master` |
| Add real visual proof and a custom social preview | No authentic extension screenshot exists in the published repository; GitHub currently uses the account avatar | Capture the extension in use and add it to the README and repository Settings → General → Social preview. |
| Repair the shared `--export-selection` route before documenting it | The authenticated CLI probe failed at `linux_installation_scripts_functions/installation_config.sh:101` with an unbound array-key error | Fix and test the shared framework and target wrapper in their own worktrees; keep the command out of user-facing README examples until it succeeds. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-09-27 | 69.6/100 | Reconciled GitHub identity `R_kgDOS32qVA`, explicitly activated this private repository for continuous review, updated its About description and ten topics, improved the README, and recorded the refreshed published commit graph at `c8219ab`. |
