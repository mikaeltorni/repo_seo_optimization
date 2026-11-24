# SEO Scorecard — linux_task_workspaces

- Canonical URL: <https://github.com/mikaeltorni/linux_task_workspaces>
- Round: 1   Date: 2026-11-25   Score: 40.5/100 (30/74 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `main` at `b1edd559cd9481da77a9db4b07f15b2e684c3d83`. Private via authenticated API (immutable ID `R_kgDOU-z5AQ`).
- Scope: authenticated GitHub evidence at the recorded default-branch commit. Local improvements are recorded separately.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | GNOME workspace and tmux snapshot CLI | Linux Task Workspaces is a GNOME workspace and tmux snapshot CLI for users who want to save and restore named window layouts, monitors, and terminal sessions. |
| Secondary | rust, gnome, ubuntu, tmux, workspace-management | Platform, implementation, and setup terminology reflected in the installer or its dependencies. |
| Long-tail | window-layout, session-restoration, multi-monitor; install task_workspaces; configure GNOME workspace and tmux snapshot CLI; verify GNOME workspace and tmux snapshot CLI | Covers concrete setup, configuration and verification requests. |
| Confusable with | [Another Window Session Manager](https://extensions.gnome.org/extension/4709/another-window-session-manager/) | Use the precise project role and command from its README. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 0 | GitHub About returned '' (0 characters). | Match the proposed README definition in GitHub About. |
| A2 | Topics | 4 | 0 | GitHub returned 0 topics. | Add the relevant topics drafted below. |
| A3 | Homepage URL | 2 | 0 | GitHub homepage is empty. | Use a supported release or other in-scope primary start page when available. |
| A4 | Name fit | 3 | 1.5 | `linux_task_workspaces` is descriptive; the installation entry point is `bash install.sh` and the user command is `tws`. | Retain the repository name and expose the actual entry point in the README. |
| A5 | Social preview | 3 | 1.5 | GitHub GraphQL usesCustomOpenGraphImage=false. A verified 1280×640 project card is tracked as docs/social-card.png. | Set the prepared project-specific social preview in repository settings. |
| B1 | H1 | 3 | 3 | Published main heading: Linux Task Workspaces — GNOME workspace and tmux snapshot CLI. H1 count: 1. | — |
| B2 | Value proposition | 3 | 3 | Published README at `b1edd55` opens with a project definition. | — |
| B3 | Badges | 2 | 1 | The README has three tracked activity badges with dated values. The branch count changed after the badge snapshot. | Refresh the snapshot during the next measured update. |
| B4 | Visual proof | 3 | 0 | No above-the-fold workflow image or diagram in the published README. | Use a real screenshot or an explanatory workflow diagram if it adds useful context. |
| B5 | Instant start | 2 | 1 | The published opening includes an install command, with partial first-result or documented runtime verification. | Put component discovery and a scoped installation check near the top. |
| B6 | Navigation | 2 | 2 | Published README: 412 lines; compact navigation exists. | — |
| C1 | Required sections | 3 | 1.5 | Published topics include `Quick start`, `Disclaimer`, `Tmux continuity after reboot`, `Installer lifecycle`. | Keep installation, usage, settings, troubleshooting and the license discoverable. |
| C2 | Heading semantics | 3 | 1.5 | Published README has 5 headings; examples: `Quick start`, `Disclaimer`, `Tmux continuity after reboot`, `Installer lifecycle`. | Use specific headings and preserve working anchors. |
| C3 | Keyword coverage | 3 | 1.5 | Published title: Linux Task Workspaces — GNOME workspace and tmux snapshot CLI. The target phrase is 'GNOME workspace and tmux snapshot CLI'. | Use project-specific terminology where it helps people find a command. |
| C4 | Runnable examples | 2 | 1 | markdown-it rendered 8 fenced examples (0 without a language); this audit covers component metadata and relevant fixtures rather than every optional or privileged example. | Keep examples concrete and bound verification claims to the performed checks. |
| C5 | Accessible references | 2 | 2 | Rendered README: 10 distinct references, 0 confirmed missing, 0 unresolved. | — |
| C6 | Positioning | 2 | 1 | README documents the intended application and installer scope. | Describe the project in terms of the specific problem it solves. |
| D1 | Question-shaped FAQ | 3 | 0 | 0 published question headings. | Use question headings for documented setup problems where they help navigation. |
| D2 | `llms.txt` | 2 | N/A | Owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 0 | Proposed definition and published About differ. | Reuse the opening sentence as the About description. |
| D4 | Disambiguation | 2 | 1 | Related public result: [Another Window Session Manager](https://extensions.gnome.org/extension/4709/another-window-session-manager/). Published heading: Linux Task Workspaces — GNOME workspace and tmux snapshot CLI. | Lead with the project-specific role and audience. |
| D5 | Machine-readable metadata | 1 | 0 | `Cargo.toml` does not provide a descriptor aligned with the proposed About text. | Match metadata when a public distribution is introduced. |
| E1 | License | 3 | 3 | GitHub GraphQL licenseInfo.spdxId=MIT. Published `LICENSE` included; MIT acknowledgement in README: True. | — |
| E2 | Community files | 2 | N/A | Owner-only review and owner policy exclude public community files. | — |
| E3 | Templates | 2 | N/A | Owner-only review and owner policy exclude public community files. | — |
| E4 | Community Standards | 3 | N/A | Owner-only review and owner policy exclude public community files. | — |
| F1 | Published site | 2 | N/A | Owner policy excludes static docs sites. | — |
| F2 | Titles and descriptions | 2 | N/A | Owner policy excludes static docs sites. | — |
| F3 | Share cards | 2 | N/A | Owner policy excludes static docs sites. | — |
| F4 | Crawlability | 2 | N/A | Owner policy excludes static docs sites. | — |
| F5 | Structured data | 2 | N/A | Owner policy excludes static docs sites. | — |
| G1 | Published artifact | 3 | 0 | Authenticated GitHub APIs report 0 tags and 0 releases. | Choose an approved release channel when a stable artifact is ready. |
| G2 | Registry metadata | 3 | 0 | No published GitHub artifact to compare with About or README metadata. | Record metadata with the approved artifact. |
| G3 | Releases | 2 | 0 | Authenticated GitHub APIs report 0 tags and 0 releases. | Publish versioned release notes once packaging and visibility are approved. |
| G4 | Install parity | 2 | 0 | No published release artifact to compare with installation examples. | Run the release-artifact smoke check after packaging. |
| H1 | Own-network cross-links | 3 | 1.5 | MT Stack local workstation profile names this owner. The published owner README records some related projects. | Keep private references inside the authorized network. |
| H2 | Directories and lists | 3 | N/A | Public promotion would disclose the private repository. | — |
| H3 | Canonical write-up | 2 | N/A | Public promotion would disclose the private repository. | — |
| H4 | Profile surfaces | 2 | N/A | Public promotion would disclose the private repository. | — |
| I1 | Activity | 2 | 2 | API and fetched origin/main HEAD `b1edd55` on 2026-11-25: Merge branch 'docs/linux_task_workspaces_release-readiness'. `pushedAt` 2026-11-24T22:31:31Z. See graph below. | — |
| I2 | Release cadence | 1 | 0 | Authenticated GitHub APIs report 0 tags and 0 releases. | Reassess once a supported release is adopted. |
| I3 | Triage | 1 | 1 | Authenticated open issue/PR lists returned 0/0. | — |
| I4 | Entry point | 1 | 0 | GitHub Issues enabled=True; Discussions enabled=False; no pinned issue in the empty open list. | A pinned quickstart is a separate GitHub write. |

### Recent default-branch commit graph (I1 evidence)

GitHub commits API and the fetched tracking ref both resolve to `b1edd559cd9481da77a9db4b07f15b2e684c3d83`. The branch contained 4 commits in the 30 days to 2026-11-25.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/main
```

```text
*   b1edd55 2026-11-25 Merge branch 'docs/linux_task_workspaces_release-readiness'
|\
| * e98dcef 2026-11-25 docs: prepare installation and release discovery
|/
*   edb4120 2026-11-19 Merge branch 'fix/linux_task_workspaces_standalone-stack'
|\
| * 09dd2be 2026-11-19 fix: exercise bundled Task Workspaces installer
|/
*   7bd76c7 2026-10-25 Merge verified installer documentation
|\
| * bfb78ea 2026-10-25 docs: document installer lifecycle and standalone support
* | ec0f0bf 2026-10-25 Merge verified standalone lifecycle support
|\|
| * 28d16f0 2026-10-25 fix: refresh verified standalone selection support
* | dd59306 2026-10-25 Merge Task Workspaces shared installer lifecycle
|\|
| * c21d843 2026-10-25 fix: expose Task Workspaces through the shared installer lifecycle
* | 2f0ba13 2026-10-25 Merge standalone installer support
|\|
| * 2759ed1 2026-10-25 fix: ship licensed installer support without private downloads
|/
```

### Local release preparation

Documentation commit `e98dcef` is included in local `main` at `b1edd55`. Added a scoped quickstart, component and license navigation, three dated activity badges, and a 1280×640 project preview.

The candidate README rendered successfully. All 10 rendered links and image references resolved. An isolated home verified component listing, detection, and JSON selection export.

Clarified the bundled installer framework. Locked Rust tests, strict Clippy, rustfmt, and 7 Node checks passed. One optional Rust check is marked ignored.

The opening audit scored `edb4120` at 32.4/100. GitHub now serves the documented release changes on this private branch.

## Not applicable
| ID | Reason |
| --- | --- |
| D2 | Owner policy excludes llms.txt. |
| E2 | Owner-only review and owner policy exclude public community files. |
| E3 | Owner-only review and owner policy exclude public community files. |
| E4 | Owner-only review and owner policy exclude public community files. |
| F1 | Owner policy excludes static docs sites. |
| F2 | Owner policy excludes static docs sites. |
| F3 | Owner policy excludes static docs sites. |
| F4 | Owner policy excludes static docs sites. |
| F5 | Owner policy excludes static docs sites. |
| H2 | Public promotion would disclose the private repository. |
| H3 | Public promotion would disclose the private repository. |
| H4 | Public promotion would disclose the private repository. |

## Penalties
| ID | Penalty | Points | Evidence |
| --- | --- | ---: | --- |
| None | None | 0 | This run found no confirmed penalty instances. Unresolved link checks are listed under C5. |

## Pending user actions
| Action | Why it needs the user | Exact command / draft |
| --- | --- | --- |
| Apply prepared GitHub metadata | This changes the live private repository metadata. | `gh repo edit mikaeltorni/linux_task_workspaces --description 'Linux Task Workspaces is a GNOME workspace and tmux snapshot CLI for users who want to save and restore named window layouts, monitors, and terminal sessions.' --add-topic rust --add-topic gnome --add-topic ubuntu --add-topic tmux --add-topic workspace-management --add-topic window-layout --add-topic session-restoration --add-topic multi-monitor` |
| Social preview | Setting the preview is a GitHub repository setting. | Upload `/home/mk/projects/linux_task_workspaces/docs/social-card.png` in Settings → General → Social preview. |
| Release and support surfaces | A published artifact or pinned quickstart needs an explicit release or support decision. | Confirm the stable version and artifact channel. Quickstart draft: “Start with `bash install.sh --list-components` and follow the README.” |

## Round history
| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-11-25 | 40.5/100 | Measured authenticated GitHub default branch `b1edd55` and verified local release documentation at `e98dcef`. |
