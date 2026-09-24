# SEO Scorecard — codex

- Canonical URL: <https://github.com/mikaeltorni/codex>
- Round: 2   Date: 2026-09-24   Score: 48.1/100 (39/81 raw, 0 penalty)
- Verdict: GitHub About and topics now identify the repository as a personal OpenAI Codex CLI fork; README, package metadata, and install links remain upstream-owned.
- Public remote status: GitHub's default `main` is `506a328d`; About and four focused topics are updated. The local `main` is 21 commits ahead of its remote tracking branch and the active feature branch is one commit ahead, so those histories were left untouched. GitHub reports `pushedAt` 2026-09-24T13:35:29Z.

## Keyword model
| Role | Terms | Why |
| --- | --- | --- |
| Primary | Codex CLI coding agent | Exact product phrase used in the README and the fork's About description. |
| Secondary | local coding agent; terminal coding agent; OpenAI Codex; AI coding CLI | Adjacent searches supported by the README's definition and install instructions. |
| Long-tail | install Codex CLI on Mac or Linux; install Codex CLI on Windows; run Codex with a ChatGPT plan; Codex command-line coding agent | Specific tasks answered by the quickstart. |
| Confusable with | Codex Web; Codex IDE integration; Codex desktop app | The README explicitly distinguishes these experiences. |

## Criteria
| ID | Criterion | Max | Score | Evidence | Gap / next action |
| --- | --- | ---: | ---: | --- | --- |
| A1 | About description | 3 | 3 | `gh repo view mikaeltorni/codex --json description` → “Personal fork of OpenAI Codex CLI, a locally running terminal coding agent for software developers.” | — |
| A2 | Topics | 4 | 4 | `gh repo view mikaeltorni/codex --json repositoryTopics` → `codex-cli`, `openai-codex`, `coding-agent`, and `terminal`, all matching the README's CLI/product description | — |
| A3 | Homepage URL | 2 | 0 | gh repo view mikaeltorni/codex --json homepageUrl → empty | A separate homepage is not needed while the README routes to upstream documentation. |
| A4 | Name fit | 3 | 3 | GitHub name `codex` and README's Codex CLI definition → exact product name | The fork name mirrors upstream; keep its fork relationship clear. |
| A5 | Social preview | 3 | 0 | gh repo view mikaeltorni/codex --json usesCustomOpenGraphImage → false | A distinct custom preview is only useful if the fork becomes a separately maintained project. |
| B1 | H1 | 3 | 0 | README.md → begins with centered HTML paragraphs and has no Markdown H1 | Add a semantic H1 if changing the fork's README. |
| B2 | Value proposition | 3 | 3 | README.md opening paragraph → defines Codex CLI as a local coding agent from OpenAI | — |
| B3 | Badges | 2 | 0 | README.md → no repository status badges | Badges are not needed for an upstream-maintained fork. |
| B4 | Visual proof | 3 | 3 | README.md opening image and `.github/codex-cli-splash.png` in the default-branch tree → splash image appears above the quickstart with alt text | — |
| B5 | Instant start | 2 | 2 | README.md Quickstart → platform install commands, package-manager options, then `codex` | — |
| B6 | Navigation | 2 | 2 | README.md → concise Quickstart and Docs sections route readers to installation and official documentation | — |
| C1 | Required sections | 3 | 1 | README.md headings → Quickstart and Docs; install/build details are linked to docs | No usage examples beyond startup, configuration guide, troubleshooting, or limitations section is present in the README. |
| C2 | Heading semantics | 3 | 1 | README.md → H2 Quickstart/Docs and nested H3s are ordered, but the page has no H1 | Add a semantic H1 if changing the fork's README. |
| C3 | Keyword coverage | 3 | 3 | README.md opening and Quickstart → Codex CLI and coding-agent terms appear in the definition and relevant install sections | — |
| C4 | Runnable examples | 2 | 2 | README.md Quickstart → shell, PowerShell, npm, Homebrew, and `codex` commands | — |
| C5 | Accessible references | 2 | 2 | README.md → splash has alt text; relative contributing, install, and license links exist in the default-branch tree | — |
| C6 | Positioning | 2 | 2 | README.md opening → distinguishes CLI, IDE, desktop app, and Codex Web | — |
| D1 | Question-shaped FAQ | 3 | 0 | README.md → no FAQ section | Not necessary for this compact README unless repeated support questions emerge. |
| D2 | llms.txt | 2 | N/A | Owner policy: `llms.txt` is out of scope; the README and About text carry the definition | — |
| D3 | Definitional sentence | 2 | 0 | The upstream README defines OpenAI's product; this fork's About description identifies the repository's fork status and owner scope | Keep the repository description scoped to this fork without rewriting upstream product documentation. |
| D4 | Disambiguation | 2 | 2 | README.md opening → separates CLI, IDE, desktop app, and Codex Web | — |
| D5 | Machine-readable metadata | 1 | 1 | `codex-cli/package.json` → package name, description, license, and executable are declared; its repository field points to upstream | — |
| E1 | License | 3 | 3 | Default-branch tree includes `LICENSE`; repository metadata reports Apache-2.0 | — |
| E2 | Community files | 2 | N/A | Owner policy: community and contribution files are out of scope; inherited `SECURITY.md` is present in the fork tree | Review inherited community files when applying the owner-wide cleanup to this fork. |
| E3 | Templates | 2 | N/A | Owner policy: issue and pull-request templates are out of scope; six inherited issue forms are present in `.github/ISSUE_TEMPLATE/` | Review inherited templates when applying the owner-wide cleanup to this fork. |
| E4 | Community Standards | 3 | N/A | Owner policy: community and contribution files are out of scope | — |
| F1 | Published site | 2 | N/A | Owner policy: static docs sites and GitHub Pages are out of scope | — |
| F2 | Titles and descriptions | 2 | N/A | Owner policy: there are no site pages to optimize | — |
| F3 | Share cards | 2 | N/A | Owner policy: there are no site pages to carry social metadata | — |
| F4 | Crawlability | 2 | N/A | Owner policy: do not add `robots.txt` or `sitemap.xml` | — |
| F5 | Structured data | 2 | N/A | Owner policy: there are no site pages to carry structured data | — |
| G1 | Published artifact | 3 | 0 | `gh release list -R mikaeltorni/codex` → no GitHub releases | The README directs users to OpenAI's upstream release artifacts; this fork has none of its own. |
| G2 | Registry metadata mirrors the repo | 3 | 0 | `codex-cli/package.json` → the package is `0.0.0-dev` and its repository field points to `openai/codex` | This fork is not the published package source. |
| G3 | Releases | 2 | 0 | `gh release list -R mikaeltorni/codex` → no releases | No fork-specific release cadence is recorded. |
| G4 | Install parity | 2 | 0 | README install commands use OpenAI's Codex installers and package registries; the fork has no independently published install target | Do not claim this fork as the source for upstream install commands. |
| H1 | Own-network cross-links | 3 | 0 | README links to OpenAI-owned Codex docs and upstream, not to another mikaeltorni project | No relevant reciprocal owner-project link was verified. |
| H2 | Directories and lists | 3 | 0 | No owner-controlled directory placement was recorded | External submissions remain user-owned. |
| H3 | Canonical write-up | 2 | 0 | README links to official OpenAI documentation, not an owner-controlled write-up for this fork | — |
| H4 | Profile surfaces | 2 | 0 | No mikaeltorni profile README or pinned-project evidence was recorded | — |
| I1 | Activity | 2 | 2 | `gh repo view mikaeltorni/codex --json pushedAt` → 2026-09-24T13:35:29Z | — |
| I2 | Release cadence | 1 | 0 | `gh release list -R mikaeltorni/codex` → no releases | No fork-specific stable release is recorded. |
| I3 | Triage | 1 | 0 | `gh issue list -R mikaeltorni/codex --state open` → GitHub reports that issues are disabled | No owner-side public triage queue is available. |
| I4 | Entry point | 1 | 0 | No owner-pinned issue or discussion was recorded | The README already supplies the upstream quickstart. |

## Not applicable
| ID | Reason |
| --- | --- |
| D2 | llms.txt out of scope by owner policy |
| E2 | community and contribution files are out of scope by owner policy |
| E3 | community and contribution files are out of scope by owner policy |
| E4 | community and contribution files are out of scope by owner policy |
| F1 | static docs site out of scope by owner policy |
| F2 | static docs site out of scope by owner policy |
| F3 | static docs site out of scope by owner policy |
| F4 | static docs site out of scope by owner policy |
| F5 | static docs site out of scope by owner policy |

## Penalties
| ID | Penalty | Points | Evidence |
| --- | --- | ---: | --- |
| — | Broken links or missing images in the README or docs site | 0 | The splash image and README-relative contributing, install, and license targets exist in the default-branch tree; the docs-site portion is N/A by owner policy. |

## Pending user actions
| Action | Why it needs the user | Exact command / draft |
| --- | --- | --- |
| Review local Codex history before publishing selected changes | The local default branch is 21 commits ahead of its remote and the active feature branch is one commit ahead; these commits may include unrelated user work. | Review each branch and push only the commits intentionally selected for the public fork. |
| Review inherited community files and issue forms | Owner policy excludes these files from public repositories; upstream-oriented files are present in this fork. | Inspect `SECURITY.md` and `.github/ISSUE_TEMPLATE/` before any owner-policy cleanup commit. |

## Round history
| Round | Date | Score | What changed |
| --- | --- | ---: | --- |
| 1 | 2026-09-23 | 42.0/100 | Fresh GitHub inventory baseline for the newly public fork; README, metadata, license, release state, and issue availability were measured without changing the fork. |
| 2 | 2026-09-24 | 48.1/100 | Updated About and topics to distinguish the personal fork from OpenAI's upstream; preserved the 21 local default-branch commits and one unpublished feature-branch commit. |
