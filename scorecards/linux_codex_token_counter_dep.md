# SEO Scorecard — linux_codex_token_counter_dep

- Canonical URL: <https://github.com/mikaeltorni/linux_codex_token_counter_dep>
- Round: 1   Date: 2026-12-15   Score: 50.6/100 (41.0/81 raw, 0 penalty)
- Verdict: in progress
- GitHub default branch: `master` at `ebdeb87c4a09aa7fe94b8c72856e9a1b0ef0cfc3` on 2026-12-29. Public repository ID `R_kgDOWToPfg`.
- The score and penalties reflect the dated round above. The 2026-12-29 publication check updates B3 and I1 evidence only.

## Keyword model
Linux Codex token counter, local rollout usage, rolling Git commit counts.

## Criteria
| ID | Criterion | Max | Score | Evidence | Action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | About identifies both data sources and ACC. | — |
| A2 | Topics | 4 | 0 | GitHub returned no topics. | — |
| A3 | Homepage URL | 2 | 0 | Homepage field is empty. | — |
| A4 | Name fit | 3 | 3 | Slug includes Linux, Codex and token counter. | — |
| A5 | Social preview | 3 | 0 | No custom Open Graph image. | — |
| B1 | H1 | 3 | 3 | H1 names the Linux Codex counter. | — |
| B2 | Value proposition | 3 | 3 | Opening explains local usage and the two consumers. | — |
| B3 | Badges | 2 | 2 | Scored round — Three activity badges at 982b3bf. Images, issues and activity returned HTTP 200. Commits page returned 429, API verified. Update on 2026-12-29 — At `ebdeb87`, the README opening has Last commit, Commit activity and Issues. All three images and their three GitHub destinations returned HTTP 200. | — |
| B4 | Visual proof | 3 | 0 | No screenshot or sample output. | — |
| B5 | Instant start | 2 | 2 | Two runnable commands in the opening. | — |
| B6 | Navigation | 2 | 1 | Two descriptive H2 headings, no contents list. | — |
| C1 | Required sections | 3 | 1.5 | Installation and rolling project commits documented. No FAQ. | — |
| C2 | Heading semantics | 3 | 3 | Both H2 headings describe their content. | — |
| C3 | Keyword coverage | 3 | 3 | Opening covers Codex, Linux, token usage and project commits. | — |
| C4 | Runnable examples | 2 | 2 | Isolated empty-home query and installer tested. | — |
| C5 | Accessible references | 2 | 1 | Mt_stack linked by name. One activity link rate-limited. | — |
| C6 | Positioning | 2 | 2 | Distinguishes local rolling counts from calendar queries. | — |
| D1 | Question-shaped FAQ | 3 | 0 | No question headings. | — |
| D2 | llms.txt | 2 | N/A | Excluded by central policy. | — |
| D3 | Definitional sentence | 2 | 2 | First paragraph defines a shared reader. | — |
| D4 | Disambiguation | 2 | 2 | README separates commit totals and token counts. | — |
| D5 | Machine-readable metadata | 1 | 0 | No citation metadata in tracked tree. | — |
| E1 | License | 3 | 3 | GitHub identifies MIT. | — |
| E2 | Community files | 2 | N/A | Excluded by central policy. | — |
| E3 | Templates | 2 | N/A | Excluded by central policy. | — |
| E4 | Community Standards | 3 | N/A | Excluded by central policy. | — |
| F1 | Published site | 2 | N/A | Excluded by central policy. | — |
| F2 | Titles and descriptions | 2 | N/A | Excluded by central policy. | — |
| F3 | Share cards | 2 | N/A | Excluded by central policy. | — |
| F4 | Crawlability | 2 | N/A | Excluded by central policy. | — |
| F5 | Structured data | 2 | N/A | Excluded by central policy. | — |
| G1 | Published artifact | 3 | 0 | Source checkout only in installation instructions. | — |
| G2 | Registry metadata mirrors the repo | 3 | 0 | No package registry linked. | — |
| G3 | Releases | 2 | 0 | No latest release on GitHub. | — |
| G4 | Install parity | 2 | 0 | No separate distribution to compare. | — |
| H1 | Own-network cross-links | 3 | 1.5 | Counter links to the hub. Registration remains local. | — |
| H2 | Directories and lists | 3 | 0 | No directory listing linked. | — |
| H3 | Canonical write-up | 2 | 0 | No separate write-up linked. | — |
| H4 | Profile surfaces | 2 | 0 | No profile promotion verified. | — |
| I1 | Activity | 2 | 2 | Published HEAD ebdeb87 2026-12-29 Merge branch 'docs/linux_codex_token_counter_dep_installer-performance' matches origin/master. GitHub pushedAt=2026-12-29T13:22:35Z. See the graph below. | — |
| I2 | Release cadence | 1 | 0 | No release listed. | — |
| I3 | Triage | 1 | 1 | GitHub reported zero issues. | — |
| I4 | Entry point | 1 | 0 | No pinned issue identified. | — |

### Recent default-branch commit graph (I1 evidence)

On 2026-12-29, GitHub’s commits API and the fetched `origin/master` agreed on `ebdeb87c4a09aa7fe94b8c72856e9a1b0ef0cfc3`.
The published tree does not include a root `CITATION.cff`. The README links to MT Stack.

```bash
git log --graph --oneline --date=short --no-decorate --pretty=format:'%h %ad %s' -n 12 origin/master
```

```text
*   ebdeb87 2026-12-29 Merge branch 'docs/linux_codex_token_counter_dep_installer-performance'
|\
| * 3c67f63 2026-12-29 docs(linux_codex_token_counter_dep): guide efficient installer updates
|/
*   ef1d870 2026-12-25 Merge branch 'chore/linux_codex_token_counter_dep_refresh-installer-support'
|\
| * 3947b68 2026-12-25 chore(installer): refresh shared installer support
|/
*   7f902c7 2026-12-25 Merge branch 'refactor/linux_codex_token_counter_dep_rust-overhaul'
|\
| * 486c598 2026-12-25 perf: read project commit histories concurrently
| * 2cc733f 2026-12-25 perf: skip unrelated rollout lines before parsing
|/
*   73ca623 2026-12-24 Merge branch 'docs/linux_codex_token_counter_dep-complete-setup-docs'
|\
| * 3934ce3 2026-12-24 docs: complete setup, configuration and removal instructions
|/
*   90154bc 2026-12-23 Merge branch 'docs/linux_codex_token_counter_dep_user-friendly-readme'
|\
| * af5a520 2026-12-23 docs: add requirements, install steps and FAQ to README
|/
*   b52942a 2026-12-23 Merge branch 'refactor/linux_codex_token_counter_dep_clean-code-round2'
|\
```

## Not applicable
Central exclusions cover D2, E2–E4 and F1–F5.

## Penalties
None applied.

## Pending user actions
Review topics and a worked output example before further publication.

## Round history
| Round | Date | Score | What changed |
| --- | --- | --- | --- |
| 1 | 2026-12-15 | 50.6/100 | Verified the public owner, metadata, install path and README links. |
