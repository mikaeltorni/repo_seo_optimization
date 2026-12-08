# SEO Scorecard — mt_stack

- Canonical URL: <https://github.com/mikaeltorni/mt_stack>
- Round: 3   Date: 2026-11-26   Score: 58/100 (47/81 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `7f77f9488ad3c6ada83d43103bfbbc90731dc638`. GitHub repository ID `R_kgDOV7XcKg`. Public.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | Ubuntu GNOME workstation installer | Select independent Ubuntu desktop and developer tools from a terminal installer. |
| Secondary | GNOME workstation, Linux setup, component menu, standalone installers, developer desktop | Established concepts supported by the documented interface. |
| Long-tail | preview an Ubuntu workstation setup from GitHub, install only one GNOME component, inspect available workstation tools, reuse existing owner checkouts, choose a workstation profile | Concrete setup queries answered by the docs. |
| Confusable with | system provisioning and desktop bootstrap aggregators | Distinguish the project using the command and scope from the README. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | GitHub description matches the first README sentence verbatim and identifies Ubuntu GNOME users, purpose and scope. | — |
| A2 | Topics | 4 | 2 | GitHub returned 11 relevant topics (codex, desktop-configuration, developer-tools, gnome, gnome-shell, installer, linux, linux-setup, setup-script, ubuntu, workstation). The implementation languages are absent. | Add accurate Bash and Python topics and a workstation setup term. |
| A3 | Homepage URL | 2 | 0 | GitHub homepage is empty. GitHub releases and tags are empty. | Choose a canonical entry URL if a supported release is published. |
| A4 | Name fit | 3 | 1.5 | The GitHub name `mt_stack` matches the clone directory. The H1 and About text supply the Ubuntu GNOME context. | Keep the descriptive README entrypoint. |
| A5 | Social preview | 3 | 1.5 | GitHub reports usesCustomOpenGraphImage=False. The published docs/social-card.png is a 1280×640 PNG. | Set the reviewed card in GitHub Settings. |
| B1 | H1 | 3 | 3 | Exactly one rendered H1, MT Stack — Ubuntu GNOME Workstation Installer. | — |
| B2 | Value proposition | 3 | 3 | First prose sentence describes selecting Ubuntu desktop tools and coding-agent setup from separate Git repositories. | — |
| B3 | Badges | 2 | 2 | All three opening activity badges and destination links resolved. SVG labels show 7 commits/month, 0 open issues, and last commit yesterday. | — |
| B4 | Visual proof | 3 | 3 | Opening README diagram shows the focused-window outline installer preview with descriptive alt text. The published SVG resolved. | — |
| B5 | Instant start | 2 | 2 | Anonymous clone and documented quickstart passed. The three-line preview emitted 27 commands, followed by a verified single-owner preview and outline component catalog. The published workstation defaults ran on Ubuntu. | — |
| B6 | Navigation | 2 | 2 | The 447-line README has four verified section navigation anchors and a license link near the opening. | — |
| C1 | Required sections | 3 | 3 | Published sections describe features, Ubuntu prerequisites, installation, examples, component options, six FAQs and MIT licensing. Contribution files are excluded by owner policy. | — |
| C2 | Heading semantics | 3 | 1.5 | GitHub rendered 20 headings with one H1 and no skipped levels. The generic Start and Requirements and behavior headings carry little context. | Use specific headings when those sections next change. |
| C3 | Keyword coverage | 3 | 1.5 | Ubuntu GNOME workstation installer appears in the H1 and opening paragraph. Headings cover workstation setup, selectable components and related owners. | Use the exact primary phrase in additional headings where natural. |
| C4 | Runnable examples | 2 | 1 | All 14 fenced blocks are tagged. Published hub suite passed 11 checks, and the public cold workstation quickstart ran. Linked defaults require the prepared Programming Prompts installer checkout at this SHA. | Maintain the linked-profile source fix locally until delivery is requested. |
| C5 | Accessible references | 2 | 2 | All 28 unique destination and image URLs returned HTTP 200, and all four navigation fragments match headings. The diagram has descriptive alt text. | — |
| C6 | Positioning | 2 | 2 | README explains supported Ubuntu/X11 use, selection in both profiles, and the scope of independently maintained owner repositories. | — |
| D1 | Question-shaped FAQ | 3 | 3 | GitHub rendered six task-shaped FAQ headings with standalone answers about Ubuntu, preview, authentication, updates, selection and prompts. | — |
| D2 | llms.txt | 2 | N/A | Owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 2 | Exact MT Stack definition occurs both as the first rendered prose sentence and in GitHub About. | — |
| D4 | Disambiguation | 2 | 2 | About text and README specify Ubuntu GNOME desktop and coding tools. Topics include Ubuntu, GNOME and workstation. Search results for the general phrase include operating-system installers, reinforcing the desktop setup distinction. | — |
| D5 | Machine-readable metadata | 1 | 0 | Published tree has neither CITATION.cff nor an aligned package description/keywords manifest. Repository manifests describe child owners. | Evaluate citation metadata if the project needs it. |
| E1 | License | 3 | 3 | GitHub identifies MIT. The README names MIT and links the published LICENSE.md, which returned HTTP 200. | — |
| E2 | Community files | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E3 | Templates | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E4 | Community Standards | 3 | N/A | Community profile checked. Owner policy excludes public community and contribution files. | — |
| F1 | Published site | 2 | N/A | Owner policy excludes independent documentation websites. | — |
| F2 | Titles and descriptions | 2 | N/A | Owner policy excludes independent documentation websites. | — |
| F3 | Share cards | 2 | N/A | Owner policy excludes independent documentation websites. | — |
| F4 | Crawlability | 2 | N/A | Owner policy excludes independent documentation websites. | — |
| F5 | Structured data | 2 | N/A | Owner policy excludes independent documentation websites. | — |
| G1 | Published artifact | 3 | 0 | The GitHub release and tag API responses are empty. The verified entrypoint is a Git clone and shell installer. | Assess an artifact only with a supported release plan. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No release or package metadata can be compared with GitHub About in this round. | Check description and support links if an artifact is adopted. |
| G3 | Releases | 2 | 0 | GitHub reports zero releases and zero tags. The published tree has no changelog. | Prepare release notes for an approved milestone. |
| G4 | Install parity | 2 | 0 | Verified source preview and Ubuntu workstation installation. The independent-release check awaits an artifact. | Verify artifact and README parity when a release exists. |
| H1 | Own-network cross-links | 3 | 0 | Read the public default-branch README of each of the 14 linked owners. Zero link back to the hub. | Add reciprocal references where the owner guide has a concrete integration use case. |
| H2 | Directories and lists | 3 | 0 | A search for the exact GitHub slug with GNOME, Ubuntu and directory terms returned no listing. No submission was reviewed. | Evaluate a maintained list where the installer fits the listing criteria. |
| H3 | Canonical write-up | 2 | 0 | Published tree and GitHub discussions contain no separate canonical guide with a hub backlink. | A distinct project guide can be evaluated when needed. |
| H4 | Profile surfaces | 2 | 0 | GitHub GraphQL returned four profile pins, with MT Stack absent. The profile README endpoint returned 404. | Record profile evidence when a placement is requested. |
| I1 | Activity | 2 | 2 | HEAD 7f77f94 (2026-11-25, Merge branch feat/mt_stack_public_seven-owner-release) matches origin/master. pushedAt=2026-11-25T14:29:03Z. See graph below. | — |
| I2 | Release cadence | 1 | 0 | GitHub returned zero releases. The published README makes no recent stable-release claim. | Evaluate cadence at the next approved release. |
| I3 | Triage | 1 | 1 | The GitHub issues endpoint returned zero open issues or pull requests. Issues are enabled. | — |
| I4 | Entry point | 1 | 0 | GitHub GraphQL returned zero pinned issues and discussions. Discussions are disabled. | A pinned quickstart requires a publication decision. |

### Recent default-branch commit graph (I1 evidence)

Matched the authenticated GitHub API commit and fetched origin/master.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   7f77f94 2026-11-25 Merge branch 'feat/mt_stack_public_seven-owner-release'
|\
| * 1c4838b 2026-11-25 docs: document optional public owners and VM verification
* | 8200c4a 2026-11-25 Merge branch 'feat/mt_stack_public_seven-owner-release'
|\|
| * dffd5c0 2026-11-25 feat: integrate seven public Linux setup repositories
|/
*   2b77523 2026-11-25 Merge branch 'docs/mt_stack_public_public-discovery'
|\
| * faa7152 2026-11-25 docs: finalize the public MT Stack quickstart
|/
* 7f4c242 2026-11-25 chore: publish MT Stack source snapshot
```

### Membership backlink evidence (2026-12-01; supplemental, not a new scored round)

GitHub API reports public hub `master` at `7f77f9488ad3c6ada83d43103bfbbc90731dc638`.
Its published registry lists 12 owners. Fetching each owner's published default-branch
README found a link to the hub in three: `linux_automatic_window_tiling`,
`linux_taskbar_window_count`, and `linux_taskbar_monitor`. The other nine did not
contain the hub URL. This is a new observation, not a recalculation of the older
round 3 H1 score; a complete fresh round remains necessary before rescoring.

The local registries and published registry together identify 13 owners. All 13
local default checkouts now put the same linked Mt_stack membership sentence
immediately below the README title. These local documentation commits have not
been published, so they do not establish the corresponding GitHub content.
Both local hub instruction files require the same sentence for newly linked owners.

### Private workstation integration evidence (2026-12-02)

GitHub reports the hub's public master at `7f77f9488ad3c6ada83d43103bfbbc90731dc638`.
Its published public registry excludes Agent Command Center and Phrase
Automation. Its published workstation profile predates the Phrase Automation
entry. GitHub reports both owner repositories as private.

Local clean-history master `4e5388b` adds Phrase Automation to the optional
workstation profile. Agent Command Center can be selected independently. The
CLI and interactive menu install ACC before Phrase Automation when needed and
reuse the installed API on a repeat installation. The public linked registry
is unchanged by this integration.

Both local hub suites passed. Clean-home probes ran the real owner installers
and verified the installed ACC help and session list with Phrase Automation
absent, then both CLIs and Phrase Automation's generated service unit in a second
home. Native provider and GNOME actions used fixtures. Both owner READMEs now
link to this hub. The scored evidence still reflects the published revision.

### Component prerequisite evidence (2026-12-02)

The public repository inventory matched all 29 tracked public identities.
GitHub still serves public `master` at `7f77f948ad3c6ada83d43103bfbbc90731dc638`,
which matches the fetched remote-tracking ref. The local public hub contains
`3ed1d97`, `e24dfb9`, and `88f49b9` for component dependency planning and
`b168bc9`, `6c9a73f`, and `1bea20b` for the installer guide. The local archive
contains `d58ab18`, `7d4fb68`, `bd0420a`, and `a8fc99d` for its profile changes.

Both hub suites passed using isolated checkouts and terminal fixtures, including
single-owner configuration. An isolated TTS checkout delegated the missing
Codex CLI once, then reused it on reconfigure. The TTS owner suite passed 252
tests, and the original setup chain passed 55 compatibility tests. Live owner
catalogs confirmed 44 dependency entries across four profiles. Fourteen affected
owner READMEs place the dependency note directly after Mt_stack attribution.
These are local results. The published evidence and score above remain tied to
the measured GitHub revision.

### Published quickstart and local verification

Published `master` at `7f77f94` passed an anonymous fresh clone,
workstation preview, focused-window outline catalog and the local hub suite.
The linked default at this revision requires a prepared standalone Programming
Prompts installer.

Local `master` `ad2eca9` contains the separate CLI Setup linked default,
cold query previews, LUKS privilege routing, custom sibling checkout paths,
runner updates and clearer component diagnostics. The Ubuntu VM detected all
53 workstation defaults with a simulated Back-button mouse. Local tests
exercised both full preview plans and 210 invalid selections. A subsequent
fresh VM run exercised native Codex, Code Mode IPC and the desktop runtime.
Local master `65df4f1` adds the default bottom taskbar and documents a further
54/54 component check on Ubuntu 24.04.5 with GNOME 46 on X11. The panel
runner checked eight workspaces and rejected a simulated top reservation.
Local master `c6a1d10` records the fresh Ubuntu 24.04.5 X11 run with
55 workstation defaults, eight visible favorites, five configured Cursor
extensions and all three linked skill components. The new live runner rejects
a missing Cursor pin. Both profile catalogs and 210 invalid selections passed.
The published score reflects GitHub's revision above.

### GitHub About and topics (2026-12-08)

- Before topics: codex, desktop-configuration, developer-tools, gnome, gnome-shell, installer, linux, linux-setup, setup-script, ubuntu, workstation.
- After topics: bash, codex, desktop-configuration, developer-tools, gnome, gnome-shell, installer, linux, linux-setup, python, setup-script, ubuntu, ubuntu-gnome, workstation, workstation-setup.
- Before About: MT Stack is an Ubuntu GNOME workstation installer that lets users select desktop tools and coding-agent setup from separate Git repositories.
- After About: MT Stack is an Ubuntu GNOME workstation installer that lets users select desktop tools and coding-agent setup from separate Git repositories.

Verified with `gh repo view mikaeltorni/mt_stack --json description,repositoryTopics`.
The round score above stays tied to its measured evidence until a complete re-audit.

### Local README verification (2026-12-08)

Local `master` contains `7bf8cfd` with links to all 25 manifest owners. All nine newly added repository destinations returned HTTP 200. The published score above remains tied to its measured revision.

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
| None | None | 0 | Published About, topic scope, README claims, activity badges, 28 fetched URLs and four anchors reviewed. No confirmed penalty. |

## Pending user actions
| Action | Why it needs the user | Exact command or draft |
| --- | --- | --- |
| Publish the verified local README | Local commit `7bf8cfd` awaits publication authorization. Review outgoing commits before pushing. | `git -C /home/mk/projects/mt_stack push origin master` |
| Set the custom GitHub social preview | The verified 1280×640 card is checked into the published repository. | Upload `docs/social-card.png` in Settings → General → Social preview. |
| Review topic coverage | GitHub metadata is public. | `gh repo edit mikaeltorni/mt_stack --add-topic bash --add-topic python --add-topic workstation-setup` |
| Publish the local installer fixes when the VM checks are ready | Publishing moves the public default branch. | From the MT Stack checkout, run `git push origin master` after choosing the verified revision. |
| Review packaging and promotion | New releases, profile changes, and third-party submissions require a separate publication decision. | Select a supported release or listing and verify its distribution before submission. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-11-25 | 57.4/100 | Published a reviewed clean history at the canonical URL and measured its first public README, metadata, diagram, license and installer evidence. |
| 2 | 2026-11-25 | 61.1/100 | Published a credential-free workstation quickstart and live activity badges. Verified the public tree, installer tests and 24 README destinations. |
| 3 | 2026-11-26 | 58/100 | Re-measured the seven-owner public revision, hosted badges and README destinations, and separated local Ubuntu fixes from published evidence. Topic and heading coverage were scored against the full criteria. |
