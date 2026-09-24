# seo_optimization — Private SEO Scorecards

This private repository owns the continuous SEO and documentation scorecards
for Mikael Torni's public repositories and explicitly opted-in private
repositories. The scorecards are deliberately kept out of the front-facing
project repositories so those repositories remain focused on their actual
software, prompts, research, or examples.

## Current inventory

`repositories.yaml` is the machine-readable source of truth for continuous
review. The public inventory was checked against GitHub on 2026-09-24 and
contains seven active, non-archived public repositories. Four private
repositories—`linux_taskbar_monitor`, `scripts`, `pxpipe`, and
`ARC-AGI-3-Agents`—are also active by explicit owner request. Private repository
content remains private; if a repository later becomes inactive, its scorecard
and history stay here outside continuous review.

Each scorecard is stored as `scorecards/<current-repository-name>.md`. The
immutable GitHub repository ID in `repositories.yaml` is the identity key used
to correlate a renamed repository without losing its scorecard history.

## Operating model

1. Read [AGENTS.md](AGENTS.md) before doing any work.
2. Re-discover `mikaeltorni`'s public repositories from GitHub before editing the
   inventory; do not trust a stale local list.
3. Reconcile `repositories.yaml` by immutable repository ID. Add new public
   repositories, correlate renames, and retain scorecards for repositories that
   become private, archived, or unavailable.
4. Audit each active repository using the shared GitHub SEO rubric and record
   fresh evidence in its scorecard.
5. Improve one repository at a time in a task worktree, verify the result, and
   commit each scorecard update separately.
6. Run the consistency checker before committing, and fix everything it reports.

## What a score can establish

The score measures the rubric's documented repository evidence. It is an
internal improvement checklist, not a search ranking, an indexing report, or a
prediction that an AI answer will cite the project. A full score still needs
separate visibility checks. Google says even technically eligible pages are not
guaranteed to be indexed or served, and its AI search features require an
indexed page eligible for a snippet. OpenAI identifies `OAI-SearchBot` as the
crawler used for ChatGPT search results. GitHub controls the hosting and crawler
settings for repository pages; this workflow does not add a site, `robots.txt`,
or `llms.txt` to individual repositories.

For each public repository, record the date, exact query, search engine, result
URL, and observed snippet or citation when checking its canonical GitHub URL.
Check an anonymous request to the canonical URL, a name query, and a specific
task query. A missing result is an observation, not proof of a permanent block;
repeat the check after substantive updates have had time to be discovered.
Evaluate AI answers with the same exact-query and cited-URL record. Improve
the README, About description, topics, and truthful links when a result is
unclear; do not invent activity or keyword-stuff to chase a score.

Private repository content is unavailable to anonymous visitors and public
search crawlers. The four active private repositories can be made clear to
people who have access, but their private READMEs cannot appear as public search
results while they remain private. Visibility changes belong to the owner.

Sources: [GitHub topic visibility](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/classifying-your-repository-with-topics),
[Google indexing requirements](https://developers.google.com/search/docs/essentials/technical),
[Google AI search eligibility](https://developers.google.com/search/docs/appearance/ai-features),
and [OpenAI crawlers](https://developers.openai.com/api/docs/bots).

## Verifying a round

`scripts/check_scorecards.py` enforces the invariants `AGENTS.md` requires, so a
round is never committed on an unverified number. It checks that

- every registry entry has its required keys and an existing scorecard whose
  path matches the repository's current name,
- `active_public_repositories` equals the set of public, non-archived,
  continuously reviewed entries, and every inactive entry states why,
- the `AGENTS.md` active table mirrors that same list,
- each scorecard keeps all six required sections and a canonical URL matching
  the registry, and
- each scorecard's rubric rows sum to its headline earned and applicable totals,
  the normalized score follows from them, and the round history is a contiguous
  sequence ending at the headline round.

```bash
python3 scripts/check_scorecards.py    # exits non-zero and lists every problem
python3 -m unittest discover -s tests  # 15 tests covering each failure class
```

Diagnostics go to stderr; stdout carries only the report. Set
`SEO_LOG_LEVEL=DEBUG` for the call trace, or `SEO_LOG_FILE=1` to mirror records
into `.log/`.

## Migration history

The scorecards were originally tracked at `docs/seo-scorecard.md` in the
front-facing repositories. Their histories remain intact there; the removal is
performed as a new commit after each scorecard is added here. No existing
commits are rewritten, squashed, or deleted.

This repository remains private. Pushes, directory submissions, and profile
changes require the owner's authorization; repository metadata changes are
tracked separately from commits and verified after application.
