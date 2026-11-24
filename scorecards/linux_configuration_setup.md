# SEO Scorecard — linux_configuration_setup

- Canonical URL: <https://github.com/mikaeltorni/linux_configuration_setup>
- Round: 1   Date: 2026-11-25   Score: 31.8/100 (23.5/74 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `62b5e5038e727dbdd857b9a5789279f559884b48`. Private via authenticated API (immutable ID `R_kgDOSwWN8A`).
- Scope: authenticated GitHub evidence at the recorded default-branch commit. Local improvements are recorded separately.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | Ubuntu GNOME desktop configuration | Linux Configuration Setup is an Ubuntu GNOME desktop configuration installer for users who want repeatable appearance, autostart, Kitty, and tmux settings. |
| Secondary | ubuntu, gnome, bash, gsettings, desktop-configuration | Platform, implementation, and setup terminology reflected in the installer or its dependencies. |
| Long-tail | kitty-terminal, tmux, autostart; install dark_mode; configure Ubuntu GNOME desktop configuration; verify Ubuntu GNOME desktop configuration | Covers concrete setup, configuration and verification requests. |
| Confusable with | [Ubuntu Desktop settings documentation](https://ubuntu.com/desktop/docs/en/latest/) | Use the precise project role and command from its README. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 0 | GitHub About returned '' (0 characters). | Match the proposed README definition in GitHub About. |
| A2 | Topics | 4 | 2 | GitHub returned 6 topics: dconf, desktop-configuration, gnome, gsettings, themes, ubuntu. | Add the relevant topics drafted below. |
| A3 | Homepage URL | 2 | 0 | GitHub homepage is empty. | Use a supported release or other in-scope primary start page when available. |
| A4 | Name fit | 3 | 1.5 | `linux_configuration_setup` is descriptive; the installation entry point is `bash install.sh`. | Retain the repository name and expose the actual entry point in the README. |
| A5 | Social preview | 3 | 0 | GitHub GraphQL usesCustomOpenGraphImage=false. | Set the prepared project-specific social preview in repository settings. |
| B1 | H1 | 3 | 1.5 | Published main heading: Linux Configuration Setup. H1 count: 1. | Place the project purpose in the title. |
| B2 | Value proposition | 3 | 1.5 | Published README at `62b5e50` puts setup-chain context ahead of the definition or uses a generic opening. | Lead with one statement of what the project does. |
| B3 | Badges | 2 | 0 | There is no published Last commit, Commit activity, and Issues block. | Add a dated private snapshot using tracked SVGs and authenticated GitHub destinations. |
| B4 | Visual proof | 3 | 0 | No above-the-fold workflow image or diagram in the published README. | Use a real screenshot or an explanatory workflow diagram if it adds useful context. |
| B5 | Instant start | 2 | 0 | The published first 40 lines lack a focused install and result check. | Put component discovery and a scoped installation check near the top. |
| B6 | Navigation | 2 | 0 | Published README: 510 lines; no compact navigation row. | Add a compact contents row where needed. |
| C1 | Required sections | 3 | 1.5 | Published topics include `Repository dependencies`, `Overview`, `Installation`, `Persistent X11 login (x11_session)`. | Keep installation, usage, settings, troubleshooting and the license discoverable. |
| C2 | Heading semantics | 3 | 1.5 | Published README has 20 headings; examples: `Repository dependencies`, `Overview`, `Installation`, `Persistent X11 login (x11_session)`. | Use specific headings and preserve working anchors. |
| C3 | Keyword coverage | 3 | 1.5 | Published title: Linux Configuration Setup. The target phrase is 'Ubuntu GNOME desktop configuration'. | Use project-specific terminology where it helps people find a command. |
| C4 | Runnable examples | 2 | 1 | markdown-it rendered 13 fenced examples (1 without a language); this audit covers component metadata and relevant fixtures rather than every optional or privileged example. | Keep examples concrete and bound verification claims to the performed checks. |
| C5 | Accessible references | 2 | 2 | Rendered README: 4 distinct references, 0 confirmed missing, 0 unresolved. | — |
| C6 | Positioning | 2 | 1 | README documents the intended application and installer scope. | Describe the project in terms of the specific problem it solves. |
| D1 | Question-shaped FAQ | 3 | 0 | 0 published question headings. | Use question headings for documented setup problems where they help navigation. |
| D2 | `llms.txt` | 2 | N/A | Owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 0 | Proposed definition and published About differ. | Reuse the opening sentence as the About description. |
| D4 | Disambiguation | 2 | 1 | Related public result: [Ubuntu Desktop settings documentation](https://ubuntu.com/desktop/docs/en/latest/). Published heading: Linux Configuration Setup. | Lead with the project-specific role and audience. |
| D5 | Machine-readable metadata | 1 | 0 | `Cargo.toml` does not provide a descriptor aligned with the proposed About text. | Match metadata when a public distribution is introduced. |
| E1 | License | 3 | 3 | GitHub GraphQL licenseInfo.spdxId=MIT. Published `LICENSE.md` included; MIT acknowledgement in README: True. | — |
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
| I1 | Activity | 2 | 2 | API and fetched origin/master HEAD `62b5e50` on 2026-11-19: Merge branch 'fix/linux_configuration_setup_standalone-stack'. `pushedAt` 2026-11-19T14:49:56Z. See graph below. | — |
| I2 | Release cadence | 1 | 0 | Authenticated GitHub APIs report 0 tags and 0 releases. | Reassess once a supported release is adopted. |
| I3 | Triage | 1 | 1 | Authenticated open issue/PR lists returned 0/0. | — |
| I4 | Entry point | 1 | 0 | GitHub Issues enabled=True; Discussions enabled=False; no pinned issue in the empty open list. | A pinned quickstart is a separate GitHub write. |

### Recent default-branch commit graph (I1 evidence)

GitHub commits API and the fetched tracking ref both resolve to `62b5e5038e727dbdd857b9a5789279f559884b48`. The branch contained 18 commits in the 30 days to 2026-11-25.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   62b5e50 2026-11-19 Merge branch 'fix/linux_configuration_setup_standalone-stack'
|\
| * c1a3b55 2026-11-19 docs: explain active monitor owner delegation
* | 0d7e257 2026-11-19 Merge branch 'fix/linux_configuration_setup_standalone-stack'
|\|
| * 181bfb6 2026-11-19 fix: delegate active monitor placement to its standalone owner
|/
*   2badd68 2026-11-14 Merge test: remove unrelated menu fixture code
|\
| * 395bc53 2026-11-14 test: remove unrelated menu fixture code
* | 32fafd0 2026-11-14 Merge GDM documentation cleanup
|\|
| * a821e64 2026-11-14 docs: correct GDM helper fallback
* | 707da6b 2026-11-14 Merge coverage reference cleanup
|\|
| * f6b5003 2026-11-14 docs: remove stale coverage workflow references
|/
*   42ec0c3 2026-11-07 Merge kitty completion documentation
|\
| * b3c71f2 2026-11-07 docs: clarify kitty completion behavior
```

### Local release preparation

Documentation commit `a9659a2` is included in local `master` at `45a5cb3`. Test repair: `28bc172`. Added a scoped quickstart, component and license navigation, three dated activity badges, and a 1280×640 project preview.

The candidate README rendered successfully. All 16 rendered links and image references resolved. An isolated home verified component listing, detection, and JSON selection export.

Desktop, autostart, manifest, helper, and X11 fixtures use bundled support. 39 GNOME, 166 manifest, 13 helper, and 11 X11 checks (plus 2 subtests) passed.

The recorded GitHub score measures the branch served during the audit. The documentation is ready on the local default branch.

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
| Apply prepared GitHub metadata | This changes the live private repository metadata. | `gh repo edit mikaeltorni/linux_configuration_setup --description 'Linux Configuration Setup is an Ubuntu GNOME desktop configuration installer for users who want repeatable appearance, autostart, Kitty, and tmux settings.' --add-topic bash --add-topic kitty-terminal --add-topic tmux --add-topic autostart` |
| Deliver prepared changes to the private remote | GitHub scoring uses the current published branch. | `git -C /home/mk/projects/linux_configuration_setup push origin master` |
| Social preview | Setting the preview is a GitHub repository setting. | Upload `/home/mk/projects/linux_configuration_setup/docs/social-card.png` in Settings → General → Social preview. |
| Release and support surfaces | A published artifact or pinned quickstart needs an explicit release or support decision. | Confirm the stable version and artifact channel. Quickstart draft: “Start with `bash install.sh --list-components` and follow the README.” |

## Round history
| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-11-25 | 31.8/100 | Measured authenticated GitHub default branch `62b5e50` and verified local release documentation at `a9659a2`. |
