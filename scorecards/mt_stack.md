# SEO Scorecard — mt_stack

- Canonical URL: <https://github.com/mikaeltorni/mt_stack>
- Round: 4   Date: 2026-12-08   Score: 62.3/100 (50.5/81 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `d23b781371bdc2350beb034929e34d2a62d51e88`. GitHub repository ID `R_kgDOV7XcKg`. Public.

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
| A1 | About description | 3 | 3 | GitHub About is within the 50–350-character target and matches the first published README prose sentence. | — |
| A2 | Topics | 4 | 4 | GitHub reports 15 relevant topics: bash, codex, desktop-configuration, developer-tools, gnome, gnome-shell, installer, linux, linux-setup, python, setup-script, ubuntu, ubuntu-gnome, workstation, workstation-setup. They cover the Bash/Python implementation, Ubuntu/GNOME platform and workstation setup. | — |
| A3 | Homepage URL | 2 | 0 | The GitHub About homepage field is empty. | Point it to the published quickstart. |
| A4 | Name fit | 3 | 1.5 | GitHub slug and physical clone both use `mt_stack`; the public command is `bash install.sh`. The H1 disambiguates the name. | Keep the descriptive H1 and installer path. |
| A5 | Social preview | 3 | 1.5 | The published `docs/social-card.png` is 1280 × 640. GitHub reports `usesCustomOpenGraphImage=false`. | Set the existing card as the social preview. |
| B1 | H1 | 3 | 3 | One H1 reads MT Stack — Ubuntu GNOME Workstation Installer. | — |
| B2 | Value proposition | 3 | 3 | The first prose sentence names the audience and describes component selection before the quickstart. | — |
| B3 | Badges | 2 | 1 | The opening has the three activity badges. Shields rendered yesterday, 67/month, and 0 open. All images and two destinations returned HTTP 200. The commits page returned 429 and the branch commits API returned the matching SHA. | Recheck the web commits destination when GitHub accepts it. |
| B4 | Visual proof | 3 | 3 | The opening quickstart embeds the fetched workstation-selection SVG with alt text describing the displayed focused-window outline command. | — |
| B5 | Instant start | 2 | 2 | Fresh clone at the published head ran the three-line default preview, owner list, single-owner preview and outline catalog. The catalog returned the `outline` component. | — |
| B6 | Navigation | 2 | 2 | The 558-line README has four verified section links and an MIT license link before the quickstart. | — |
| C1 | Required sections | 3 | 3 | The README covers desktop prerequisites, package selection, install and configuration commands, FAQ and licensing. Owner policy excludes separate contribution files. | — |
| C2 | Heading semantics | 3 | 1.5 | Heading levels are consecutive. The generic Start and Requirements and behavior headings give limited context. | Describe the workflow in those headings when changing those sections. |
| C3 | Keyword coverage | 3 | 1.5 | The primary phrase is in the H1, first prose and quickstart H2. Examples and section descriptions cover desktop tools, linked owners, workstation profiles and component selection. | Add specific reader-facing phrasing to relevant sections. |
| C4 | Runnable examples | 2 | 1 | All 16 code fences are tagged. Isolated `bash tests/run_tests.sh` returned 18 PASS markers, and the published quickstart commands ran in a fresh clone. The commands which apply desktop changes were not executed here. | Re-run applied examples on a disposable Ubuntu GNOME VM. |
| C5 | Accessible references | 2 | 1 | 29 of 30 unique external and relative Markdown destinations returned 200. Four section fragments resolve and the SVG has descriptive alt text. The commits web destination returned 429. | Recheck the rate-limited link. |
| C6 | Positioning | 2 | 2 | The linked projects and requirements sections explain independent owners, installer-only orchestration and the supported Ubuntu GNOME environment. | — |
| D1 | Question-shaped FAQ | 3 | 3 | Six question-shaped headings cover supported Ubuntu, preview, authentication, updates, component selection and skills. | — |
| D2 | llms.txt | 2 | N/A | Owner policy excludes llms.txt. | — |
| D3 | Definitional sentence | 2 | 2 | The same Ubuntu GNOME workstation installer definition appears in the README and GitHub About. | — |
| D4 | Disambiguation | 2 | 2 | The H1, description and Ubuntu/GNOME topics distinguish the hub from OS installers and generic automation tools. The query Ubuntu GNOME workstation installer terminal component selection open source setup github surfaced adjacent desktop setup approaches. | — |
| D5 | Machine-readable metadata | 1 | 0 | The published tree has no CITATION.cff or project package description/keyword manifest. Its two JSON manifests describe installation owners. | Add repository-level citation metadata. |
| E1 | License | 3 | 3 | GitHub identifies MIT, the README names and links MIT, and LICENSE.md returned 200. | — |
| E2 | Community files | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E3 | Templates | 2 | N/A | Owner policy excludes public community and contribution files. | — |
| E4 | Community Standards | 3 | N/A | GitHub community profile reports 42%. Community files are excluded by owner policy. | — |
| F1 | Published site | 2 | N/A | Owner policy excludes independent documentation websites. | — |
| F2 | Titles and descriptions | 2 | N/A | Owner policy excludes independent documentation websites. | — |
| F3 | Share cards | 2 | N/A | Owner policy excludes independent documentation websites. | — |
| F4 | Crawlability | 2 | N/A | Owner policy excludes independent documentation websites. | — |
| F5 | Structured data | 2 | N/A | Owner policy excludes independent documentation websites. | — |
| G1 | Published artifact | 3 | 0 | GitHub reports zero releases and tags. No separately published artifact was verified for the Bash/Python source installer. | Requires a supported release and distribution decision. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | There is no verified published package or release description to compare with About. | Verify parity if an artifact is published. |
| G3 | Releases | 2 | 0 | GitHub reports zero releases and tags, and the published tree has no CHANGELOG. | Prepare release notes after the release scope is chosen. |
| G4 | Install parity | 2 | 0 | Published source preview ran. No independent distribution artifact was available for installation parity. | Verify parity if an artifact is published. |
| H1 | Own-network cross-links | 3 | 1.5 | The published manifest has 25 owners. The hub's README links to 16. The exact published owner READMEs link back from 23, giving 16 reciprocal README links. The local hub README links all 25. | Publish the hub and two monitor backlinks after reviewing outgoing commits. |
| H2 | Directories and lists | 3 | 0 | No mention was found in the current callpri/Awesome-Ubuntu-Linux or Kazhnuz/awesome-gnome READMEs. Search did not establish a qualifying listing. | Review listing fit before drafting a submission. |
| H3 | Canonical write-up | 2 | 2 | Published MIGRATION.md documents the legacy cutover, public manifest and verification, and links to the canonical hub. | — |
| H4 | Profile surfaces | 2 | 0 | GitHub GraphQL returned four profile pins without MT Stack. The profile README API returned 404. | Profile placement requires owner approval. |
| I1 | Activity | 2 | 2 | Published HEAD d23b781 2026-12-07 Merge branch 'feat/mt_stack_public_loader-pin' matches origin/master. GitHub pushedAt=2026-12-07T22:15:47Z. See graph below. | — |
| I2 | Release cadence | 1 | 0 | GitHub reports zero releases. The README documents tested Ubuntu settings without declaring a stable release. | Recheck after an approved release. |
| I3 | Triage | 1 | 1 | GitHub GraphQL returned zero open issues and zero open pull requests. | — |
| I4 | Entry point | 1 | 0 | GitHub GraphQL returned zero pinned issues and zero discussions. Issues are enabled. | Posting and pinning a quickstart needs approval. |

### Recent default-branch commit graph (I1 evidence)

GitHub's API head matched the fetched origin/master.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   d23b781 2026-12-07 Merge branch 'feat/mt_stack_public_loader-pin'
|\
| * 9de1962 2026-12-07 fix: pin vendored framework downloads to the manifest source commit and sha256-verify them
|/
*   4e2b985 2026-12-07 Merge branch 'feat/mt_stack_public_legacy-cutover'
|\
| * 703e709 2026-12-07 docs: document the MT Stack installer cutover
* | e207f80 2026-12-07 Merge branch 'feat/mt_stack_public_legacy-cutover'
|\|
| * 5aa1708 2026-12-07 feat: integrate every legacy installer owner in both profiles
|/
*   4cec7de 2026-12-05 Merge branch 'fix/mt_stack_public_acc-native-node-prerequisite'
|\
| * f22a839 2026-12-05 docs: explain Node prerequisites for ACC workstation installs
* | a157ccb 2026-12-05 Merge branch 'fix/mt_stack_public_acc-native-node-prerequisite'
|\|
| * 5a1554a 2026-12-05 fix: provision Node for ACC workstation installs
|/
*   6b746e8 2026-12-02 Merge branch 'fix/mt_stack_public_installer-dependencies'
|\
| * 6c27e96 2026-12-02 docs: align prerequisite guide with active profiles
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

### GitHub About link (2026-12-08)

The homepage field changed from empty to <https://github.com/mikaeltorni/mt_stack#ubuntu-gnome-workstation-quickstart>.
The public repository returned HTTP 200 and rendered the quickstart anchor.
GitHub returned the new homepage and the same description, topics and default
branch. Round 4 above records the pre-change baseline.

### Local citation metadata (2026-12-08)

Commit `f93a375` adds `CITATION.cff` to local master. It passed validation
against the official CFF 1.2.0 schema. Its source URL, description and MIT
license match the public GitHub repository. The shown D5 score still reflects
the measured GitHub revision.

### Reciprocal link publication review

At published hub head `d23b781371bdc2350beb034929e34d2a62d51e88`, the hub README links to 16 of 25 component
repositories. Twenty-three component READMEs link to the hub, for 16 reciprocal
pairs. The reviewed hub README and the two component README patches give 25
reciprocal pairs when checked against the exact published owner READMEs. The two
component clone-and-catalog commands passed from fresh checkouts. The hub's
citation validates against CFF 1.2.0 and matches its current About description.

| Repository | Isolated review branch | Head | Outgoing paths |
| --- | --- | --- | --- |
| MT Stack | `docs/mt_stack_seo-publication` | `5007130` | `README.md`, `CITATION.cff` |
| Active Monitor Placement | `docs/linux_active_monitor_placement_seo-publication` | `e1efee4` | `README.md`, `CITATION.cff` |
| Monitor Window Hotkeys | `docs/linux_monitor_window_hotkeys_seo-publication` | `a446a2a` | `README.md`, `CITATION.cff` |

The hub review includes local commit `c4ca6eb` as `deb0b50`. It puts
each of the 25 components in a single README table with its GitHub repository
name, URL, branch and role. All rows match the published manifest and current
GitHub metadata by repository ID, and all 25 links returned HTTP 200.
Review `5007130` also links the verified topic search beside the full
component table. The published score remains tied to the measured GitHub branch.

### GitHub search verification

The GitHub repository search query `user:mikaeltorni mt_stack in:name is:public`
returned only the canonical repository. The owner-scoped query
`user:mikaeltorni topic:workstation-setup is:public` returned it at position
1 of 2. This measures GitHub search within the
owner's public repositories.

The follow-up query
`user:mikaeltorni topic:component-selection is:public` returned MT Stack and
`linux_installation_scripts_functions`.

### MT Stack topic coverage

The [published component manifest](https://github.com/mikaeltorni/mt_stack/blob/d23b781371bdc2350beb034929e34d2a62d51e88/repositories.json)
listed 25 components. Their repository IDs, canonical URLs, and default
branches matched current GitHub metadata. The `mt-stack` topic was added to
the hub and 24 components. All existing topics were preserved. The remaining
component, `linux_codex_claude_code_setup`, had 20 topics and needs a topic
replacement to join the collection.

The [GitHub repository search](https://github.com/search?q=user%3Amikaeltorni+topic%3Amt-stack+is%3Apublic+fork%3Atrue&type=repositories)
returned exactly the 25 repositories with the new topic, including forks.
The scored round retains its original evidence and measured head.

### GitHub provider and platform metadata

The [published README](https://github.com/mikaeltorni/mt_stack/blob/d23b781371bdc2350beb034929e34d2a62d51e88/README.md)
documents the workstation setup and matching CLIs for coding-agent components, including Claude Code. GitHub readback confirmed the additional topics
`claude-code`, `coding-agents` and preservation of all existing topics.

The scored round retains its originally measured evidence.

### Canonical checkout guidance

Local hub commit `a782083` describes canonical checkout directory names and
links to the current registry's rename verification guide. The migration note
distinguishes the public hub from its archived predecessor. The legacy
status-bar origin found in the linked-install test remains a fixture for
checkout reuse. Independent review `ae9d84b` is based on GitHub head
`d23b781371bd` and changes only `MIGRATION.md` and `README.md`.

### Combined catalog and checkout naming review

Review `d8c581b` combines the verified 25-component catalog and checkout
naming guide on published head `d23b781371bd`. The catalog's names, URLs,
and branches match all 25 manifest entries. The README links to the
canonical names section in `MIGRATION.md`. The review changes
`README.md`, `MIGRATION.md`, and `CITATION.cff`.

### Linux desktop topic verification (2026-12-08)

The [published README](https://github.com/mikaeltorni/mt_stack/blob/d23b781371bdc2350beb034929e34d2a62d51e88/README.md) documents a selectable Ubuntu GNOME workstation profile with desktop tools from separate Git repositories. GitHub lists `linux-desktop` alongside all 19 previous topics. GitHub search also returns this project for the `topic:linux-desktop` filter.

### MT Stack topic coverage verification (2026-12-08)

GitHub repository metadata shows the `mt-stack` topic on the hub and all 25 repositories in the published manifest. With owner approval, the CLI installer replaced `cli-tools` with `mt-stack`, retaining its other 19 topics. GitHub repository search returns the CLI installer under `topic:mt-stack`.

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
| None | None | 0 | No confirmed penalty. The GitHub commits web endpoint returned HTTP 429; the same branch resolved through the commits API. |

## Pending user actions
| Action | Why it needs the user | Exact command or draft |
| --- | --- | --- |
| Publish the combined MT Stack documentation review | Review `d8c581b` includes the 25-component catalog, checkout naming guide, and citation on the verified GitHub base `d23b781371bd`. | After approval, run `git -C /home/mk/projects/.worktrees/mt_stack/mt_stack_docs-catalog-and-names push origin d8c581bce0b0b9576113806d2ec5f8e64c690442:refs/heads/master`. |
| Publish the `linux_active_monitor_placement` documentation review | Publish the backlink and citation for Active Monitor Placement. The checked GitHub base is `b414b3d7c784`. | After approval, run `git -C /home/mk/projects/.worktrees/linux_active_monitor_placement/linux_active_monitor_placement_docs-seo-publication push origin e1efee447a5a25d4d1bda3868acc2e395fad5885:refs/heads/feat/linux_active_monitor_placement_standalone-placement`. |
| Publish the `linux_monitor_window_hotkeys` documentation review | Publish the backlink and citation for Monitor Window Hotkeys. The checked GitHub base is `dd39668c225b`. | After approval, run `git -C /home/mk/projects/.worktrees/linux_monitor_window_hotkeys/linux_monitor_window_hotkeys_docs-seo-publication push origin a446a2a86d7e423ec85d0bcaf0a33c1d971bf831:refs/heads/feat/super-up-only-tile`. |
| Set the custom GitHub social preview | The verified 1280×640 card is checked into the published repository. | Upload `docs/social-card.png` in Settings → General → Social preview. |
| Publish the local installer fixes when the VM checks are ready | Publishing moves the public default branch. | From the MT Stack checkout, run `git push origin master` after choosing the verified revision. |
| Review packaging and promotion | New releases, profile changes, and third-party submissions require a separate publication decision. | Select a supported release or listing and verify its distribution before submission. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-11-25 | 57.4/100 | Published a reviewed clean history at the canonical URL and measured its first public README, metadata, diagram, license and installer evidence. |
| 2 | 2026-11-25 | 61.1/100 | Published a credential-free workstation quickstart and live activity badges. Verified the public tree, installer tests and 24 README destinations. |
| 3 | 2026-11-26 | 58/100 | Re-measured the seven-owner public revision, hosted badges and README destinations, and separated local Ubuntu fixes from published evidence. Topic and heading coverage were scored against the full criteria. |
| 4 | 2026-12-08 | 62.3/100 | Re-audited the published 25-owner hub, current topics, exact commit graph, installation previews, links and network reciprocity. |
