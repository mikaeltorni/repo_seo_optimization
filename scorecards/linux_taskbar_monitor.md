# SEO Scorecard — linux_taskbar_monitor

- Canonical URL: <https://github.com/mikaeltorni/linux_taskbar_monitor>
- Round: 3   Date: 2026-09-24   Score: 54.5/100 (48/88 raw, 0 penalty)
- Verdict: the README now answers five verified installation and component-selection questions; the repository remains private.
- Remote status: GitHub identifies this as a private, non-archived repository. Its About description exactly matches the README definition and 11 relevant topics are set; local and remote `master` both point to `3d74cca` and GitHub reports `pushedAt` 2026-09-24T14:06:59Z.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | Ubuntu GNOME taskbar system monitor | Describes the tested operating system, desktop, and core use in the README. |
| Secondary | Linux taskbar monitor; GNOME Shell Resource Monitor; Ubuntu system status panel; GPU and VRAM monitor; disk activity panel | Adjacent queries supported by the installer and its documented panel indicators. |
| Long-tail | show CPU and RAM usage in the Ubuntu GNOME panel; GNOME taskbar monitor with GPU VRAM and disk activity; install Resource Monitor taskbar indicators on Ubuntu 24.04 | Specific use cases supported by the README and installer. |
| Confusable with | GNOME system monitor app; Dash-to-Panel; upstream Resource Monitor extension | README distinguishes this installer from the upstream extension and unrelated panel behavior. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | gh repo view mikaeltorni/linux_taskbar_monitor --json description → exact README definition is present | — |
| A2 | Topics | 4 | 4 | gh repo view mikaeltorni/linux_taskbar_monitor --json repositoryTopics → 11 focused topics, including gnome-shell, resource-monitor, and ubuntu-desktop | — |
| A3 | Homepage URL | 2 | 0 | gh repo view mikaeltorni/linux_taskbar_monitor --json homepageUrl → empty | No published project site is in scope; leave unset unless a truthful project homepage exists. |
| A4 | Name fit | 3 | 3 | Repository name `linux_taskbar_monitor` and README H1 → both describe the Linux taskbar monitor | — |
| A5 | Social preview | 3 | 0 | gh repo view mikaeltorni/linux_taskbar_monitor --json usesCustomOpenGraphImage → false | User-owned GitHub setting: upload and select a project-specific preview if desired. |
| B1 | H1 | 3 | 3 | README.md:1 → “Linux Taskbar Monitor: GNOME System Status for Ubuntu” includes the product and desktop use | — |
| B2 | Value proposition | 3 | 3 | README.md:3-6 → defines the tested platform, GNOME version, upstream extension, and visible metrics | — |
| B3 | Badges | 2 | 0 | README.md opening → no status badges | Add badges only when they communicate an existing, maintained status surface. |
| B4 | Visual proof | 3 | 0 | Tracked image search and README opening → no screenshot or diagram illustrates the panel output | A real Ubuntu/GNOME capture would show the installed result if one is available. |
| B5 | Instant start | 2 | 2 | README.md Installation → `bash install.sh` is the standalone user-level entry point | — |
| B6 | Navigation | 2 | 2 | README.md:8-22 → Contents links cover the long guide and its nested CLI, spacing, and popup sections | — |
| C1 | Required sections | 3 | 3 | README.md headings → installation, component selection, configuration, troubleshooting, FAQ, and license details are present | — |
| C2 | Heading semantics | 3 | 3 | README.md headings → one H1, ordered H2 sections, and nested H3 reference sections | — |
| C3 | Keyword coverage | 3 | 3 | README.md H1 and opening paragraph → Linux taskbar monitor, Ubuntu, GNOME Shell, and system monitor are used naturally | — |
| C4 | Runnable examples | 2 | 2 | README.md command blocks and `bash install.sh --help` / `--list-*` output → documented installer entry points and component names match the CLI | — |
| C5 | Accessible references | 2 | 2 | README link audit → all 16 Markdown links and 14 Contents anchors resolve; linked repository targets exist | — |
| C6 | Positioning | 2 | 2 | README.md Extended Features → distinguishes this installer from upstream Resource Monitor and desktop-wide panel/window behavior | — |
| D1 | Question-shaped FAQ | 3 | 3 | README.md FAQ → five question-shaped headings with answers checked against the supported-platform notes, installer help, component manifest, and existing no-sudo/component-selection documentation | — |
| D2 | llms.txt | 2 | N/A | Owner policy: no `llms.txt`; the README and About text carry the definition | — |
| D3 | Definitional sentence | 2 | 2 | README.md opening and GitHub About description → the same exact definition appears on both surfaces | — |
| D4 | Disambiguation | 2 | 2 | README.md → identifies Resource Monitor as upstream and describes this repository's patching role | — |
| D5 | Machine-readable metadata | 1 | 1 | Cargo.toml → package description and MIT license are declared; the helper is marked `publish = false` | — |
| E1 | License | 3 | 3 | LICENSE.md and GitHub repository metadata → MIT License | — |
| E2 | Community files | 2 | 0 | `git ls-files` → no CONTRIBUTING.md, CODE_OF_CONDUCT.md, or SECURITY.md | Community files are owner-excluded when this repository is public; no files are being added. |
| E3 | Templates | 2 | 0 | `git ls-files .github` → no issue or pull-request templates | Templates are owner-excluded when this repository is public; no files are being added. |
| E4 | Community Standards | 3 | 0 | No community/contribution files or public community profile evidence were recorded | Public community-file criteria are excluded by owner policy. |
| F1 | Published site | 2 | N/A | Owner policy: static docs sites and GitHub Pages are out of scope | — |
| F2 | Titles and descriptions | 2 | N/A | Owner policy: no site pages are in scope | — |
| F3 | Share cards | 2 | N/A | Owner policy: no site pages are in scope | — |
| F4 | Crawlability | 2 | N/A | Owner policy: do not add `robots.txt` or `sitemap.xml` | — |
| F5 | Structured data | 2 | N/A | Owner policy: no site pages are in scope | — |
| G1 | Published artifact | 3 | 0 | `gh release list -R mikaeltorni/linux_taskbar_monitor` → no GitHub releases | Publish only when a stable distributable milestone exists. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | Cargo.toml → `publish = false`; no other package registry metadata was found | Keep the installer standalone unless an ecosystem package is intentionally maintained. |
| G3 | Releases | 2 | 0 | `gh release list -R mikaeltorni/linux_taskbar_monitor` → no releases | Create a release when a stable milestone is ready. |
| G4 | Install parity | 2 | 0 | README documents `bash install.sh`; no separate package-registry install command exists | — |
| H1 | Own-network cross-links | 3 | 0 | README links to the shared installer framework and upstream extension; no reciprocal link to another mikaeltorni project was found | Add reciprocal project links only when they are useful to both projects. |
| H2 | Directories and lists | 3 | 0 | No verified directory/list placement was recorded | External submissions remain user-owned. |
| H3 | Canonical write-up | 2 | 0 | No owner-controlled canonical write-up or pinned discussion was recorded | — |
| H4 | Profile surfaces | 2 | 0 | No profile README or pinned-project evidence was recorded | — |
| I1 | Activity | 2 | 2 | gh repo view mikaeltorni/linux_taskbar_monitor --json pushedAt → 2026-09-24T14:06:59Z | — |
| I2 | Release cadence | 1 | 0 | `gh release list` → no releases or release cadence | Create a release only when a stable distributable milestone exists. |
| I3 | Triage | 1 | 0 | `gh issue list -R mikaeltorni/linux_taskbar_monitor --state open` → no open issues; no response-age evidence is available | Reassess after a public support queue exists. |
| I4 | Entry point | 1 | 0 | No pinned issue or discussion leading to the quickstart was recorded | Pin one only if the repository adopts public issue/discussion support. |

## Not applicable
| ID | Reason |
| --- | --- |
| D2 | llms.txt out of scope by owner policy |
| F1 | static docs site out of scope by owner policy |
| F2 | static docs site out of scope by owner policy |
| F3 | static docs site out of scope by owner policy |
| F4 | static docs site out of scope by owner policy |
| F5 | static docs site out of scope by owner policy |

## Penalties
| ID | Penalty | Points | Evidence |
| --- | --- | ---: | --- |
| — | Broken links or missing images in the README or docs site | 0 | Local Markdown targets and heading anchors resolve; no README images are referenced, and the docs-site portion is N/A by owner policy. |

## Pending user actions
| Action | Why it needs the user | Exact command / draft |
| --- | --- | --- |
| Upload and select a custom social preview | This is a separate GitHub settings change and needs a real project image. | Create/select a project-specific preview in repository settings. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-09-23 | 43.2/100 | Fresh private-repository baseline; improved the README title, definition, and navigation, verified its local links and installer help/list surfaces, and measured authenticated GitHub metadata. |
| 2 | 2026-09-23 | 50.0/100 | Updated the GitHub About description to match the README and added six focused topics; rechecked remote metadata, branch activity, release and issue state, README links, installer help/list commands, and the registry. |
| 3 | 2026-09-24 | 54.5/100 | Added five verified FAQ answers, linked from the contents map; kept the README aligned with the installer CLI and platform boundary, then confirmed the private remote update. |
