# repo_seo_optimization — Repository SEO Scorecards

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

GitHub repository SEO scorecards track topics and README evidence, with a Rust checker for inventory and score consistency.

The registry covers repositories that are public on Mikael Törni's GitHub
or are listed in the MT Stack manifest. Scorecards live here alongside the
SEO audit evidence.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/repo_seo_optimization)](https://github.com/mikaeltorni/repo_seo_optimization/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/repo_seo_optimization)](https://github.com/mikaeltorni/repo_seo_optimization/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/repo_seo_optimization)](https://github.com/mikaeltorni/repo_seo_optimization/issues)

[Requirements](#requirements) | [Quickstart](#quickstart) | [Usage](#check-seo-scorecards-and-repository-inventory) | [Configuration](#environment-variables) | [FAQ](#frequently-asked-questions)

## Repository SEO scorecard features

- **One scorecard per repository:** scores, evidence and next actions in [`scorecards/`](scorecards/).
- **Consistency checker:** finds arithmetic mistakes, missing sections and names that do not match.
- **Inventory checks:** compares the registry with GitHub, your local checkouts and the MT Stack manifest.
- **Stable identity:** follows each repository by its GitHub ID, so a rename keeps its history.

This project records and checks audits. It does not change your repositories or promise a search ranking.

## Requirements

- Linux with Python 3, Git and [Rust](https://rustup.rs/). Python only starts the checker; Rust builds it. Developed and run on Ubuntu 24.04.5 LTS (x86_64).
- The [GitHub CLI](https://cli.github.com/) (`gh`), signed in, only for comparing the registry with GitHub.

The basic check needs no account. The first run downloads the checker's Rust packages, so it needs an internet connection.

## Quickstart

Clone this repository and check its registry and scorecards:

```bash
git clone --depth 1 https://github.com/mikaeltorni/repo_seo_optimization.git
cd repo_seo_optimization
python3 scripts/check_scorecards.py
```

There is no separate install step. The first run builds the checker into the `target` folder, which took about 20 seconds on the development computer. Later runs start at once, and an update rebuilds it automatically. A successful check prints a line that starts with `OK:`. A failed check lists every problem and exits with an error.

To update, run `git pull`. To uninstall, delete the folder. The [mt_stack](https://github.com/mikaeltorni/mt_stack) hub also lists this project.

## Check SEO scorecards and repository inventory

| Task | Command |
| --- | --- |
| Check the registry and all scorecards | `python3 scripts/check_scorecards.py` |
| Check another copy of this repository | `python3 scripts/check_scorecards.py --repo-root PATH` |
| Check local folders and their Git remotes | `python3 scripts/check_scorecards.py --checkouts-root PATH` |
| Compare with an MT Stack manifest | `python3 scripts/check_scorecards.py --stack-manifest PATH` |
| Compare with a saved GitHub inventory | `python3 scripts/check_scorecards.py --github-inventory PATH` |
| See every option | `python3 scripts/check_scorecards.py --help` |

`--stack-reference PATH` also checks a second manifest, and only works together with `--stack-manifest`.

### Verify a renamed checkout

After you rename a repository on GitHub, rename its local folder and update its `origin` remote. Then run this with the folder that holds your checkouts:

```bash
python3 scripts/check_scorecards.py --checkouts-root ~/projects
```

Follow the [full rename steps](docs/inventory.md#verify-a-renamed-checkout) if the repository has linked worktrees or belongs to MT Stack.

### Verifying a round

A round is one dated audit of a repository. Before you commit a new score, run the checker and the tests:

```bash
python3 scripts/check_scorecards.py
cargo test
```

The [scoring guide](docs/scoring.md) explains the audit steps, the checker rules and the scorecard format.

## Environment variables

Both are optional. They only control the checker's log output.

| Variable | Default | What it does |
| --- | --- | --- |
| `SEO_LOG_LEVEL` | `INFO` | Log detail; `DEBUG` shows each call |
| `SEO_LOG_FILE` | unset | Set to `1` to also write logs to `.log/seo_optimization.log` in the project folder |

For example, `SEO_LOG_LEVEL=DEBUG python3 scripts/check_scorecards.py` shows each step of one run.

## Frequently asked questions

### Where are the repository scorecards?

Look in [scorecards](scorecards/) for the current GitHub repository name.
The [registry](repositories.yaml) maps the immutable GitHub ID to that file.

### How do I verify a scorecard change?

Run the checker from the repository root using the [quickstart](#quickstart).
It checks the registry, rubric arithmetic, and round history.

### What happens when a repository is renamed?

The registry keeps the same GitHub ID, records the previous name, and moves
the scorecard to the new name with its full round history.

### What does an SEO score measure?

It measures the repository evidence documented in the rubric. Search rankings
and AI citations need their own checks. See [what a score can establish](docs/scoring.md#what-a-score-can-establish).

### Does the score include local commits?

A public score uses the published default branch and live GitHub metadata.
A scorecard can also record a locally verified change awaiting publication.

## More documentation

- [Repository inventory checks](docs/inventory.md): renamed checkouts, manifests and GitHub snapshots.
- [SEO scoring and audit process](docs/scoring.md): how rounds work and what a score means.
- [Agent and maintainer rules](AGENTS.md): the full rubric and publishing policy.
- [Programming Prompts](https://github.com/mikaeltorni/programming_prompts): includes the GitHub SEO audit prompt.
