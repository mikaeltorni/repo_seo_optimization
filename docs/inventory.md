# Repository Inventory Checks

Back to the [repo_seo_optimization README](../README.md).

How to keep `repositories.yaml` in step with GitHub, your local checkouts and the MT Stack manifest.

## Current inventory

`repositories.yaml` records the verified inventory and which repositories
receive continuous review. Private MT Stack components require the owner's
approval for continuous review.

Browse the [repositories tagged
`mt-stack` on GitHub](https://github.com/search?q=user%3Amikaeltorni+topic%3Amt-stack+is%3Apublic+fork%3Atrue&type=repositories).
The [published MT Stack manifest](https://github.com/mikaeltorni/mt_stack/blob/master/repositories.json)
lists every component by name, GitHub ID, URL, and branch.

Each scorecard is stored as `scorecards/<current-repository-name>.md`. The
immutable GitHub repository ID in `repositories.yaml` is the identity key used
to correlate a renamed repository without losing its scorecard history.

## Verify a renamed checkout

Check GitHub's immutable ID before moving a checkout or reusing its scorecard.
The same ID under a new name is a rename. A different ID identifies a separate
repository, even when both projects share history. Keep any archive under its
own name.

For example, from the directory that holds the checkouts:

```bash
gh repo view mikaeltorni/mt_stack --json id,name,url,isPrivate,isArchived,isFork,defaultBranchRef
test -d mt_stack && test ! -L mt_stack
git -C mt_stack remote get-url origin
```

Compare the GitHub identity and default branch with [the SEO registry](../repositories.yaml).
For an MT Stack component, also check the name, source URL, GitHub ID, and
branch in the [MT Stack manifest](https://github.com/mikaeltorni/mt_stack/blob/master/repositories.json).
The physical directory should match GitHub's current name exactly, and
`origin` should point to the same repository. SSH and HTTPS URLs are both
valid. Linked Git worktrees can use task-specific directory names.

Before moving the primary checkout, finish or pause work using it, check that
the destination is free, and record its linked worktrees with
`git worktree list --porcelain` from the primary checkout. After moving the
physical directory, run the following from the directory that holds the
checkouts. Substitute the current GitHub name for `mt_stack` when needed.

```bash
git -C mt_stack worktree repair
git -C mt_stack worktree list --porcelain
git -C mt_stack remote get-url origin
git -C mt_stack remote get-url --push --all origin
```

Compare the worktree paths, branches, and commit IDs with the earlier list.
Run `git status --short` in each linked worktree to confirm it still opens and
shows its working changes. If either remote destination still uses the former
name, update that URL to the verified GitHub repository before using it.

Run the registry checker with Git installed to verify all active public
checkouts together. Replace the path with the directory that holds your
checkouts.

```bash
python3 scripts/check_scorecards.py --checkouts-root /home/mk/projects
```

This checks each expected directory and every effective Git `origin` fetch
and push URL against the registry on disk. A configured push URL can
still point to the former repository name after the fetch URL is corrected.
Use the GitHub identity check above when reconciling changes on GitHub.

Include `--stack-manifest` to verify every entry in the local MT Stack manifest
against the registry by GitHub ID. It checks each component's current name,
source URL, default branch, and public visibility.

```bash
python3 scripts/check_scorecards.py --checkouts-root /home/mk/projects --stack-manifest /home/mk/projects/mt_stack/repositories.json
```


To check that the local manifest includes exactly the published components,
save the public manifest from its current default-branch commit and use
`--stack-reference` with `--stack-manifest`.

```bash
stack_branch="$(gh repo view mikaeltorni/mt_stack --json defaultBranchRef --jq .defaultBranchRef.name)"
stack_head="$(gh api "repos/mikaeltorni/mt_stack/commits/$stack_branch" --jq .sha)"
stack_reference="$(mktemp)"
gh api -X GET repos/mikaeltorni/mt_stack/contents/repositories.json -f ref="$stack_head" --jq .content |
  base64 -d > "$stack_reference"
python3 scripts/check_scorecards.py --stack-manifest /home/mk/projects/mt_stack/repositories.json --stack-reference "$stack_reference"
```

The reference supplies only the expected GitHub IDs. The check reports missing
and unexpected IDs regardless of entry order. The registry still supplies the
expected name, URL, branch, and visibility for each local entry.

## Verify a GitHub inventory snapshot

With GitHub CLI access, save the public inventory and compare it with the
registry. The checker matches immutable GitHub IDs and reports missing
active entries, new public entries, and differences in names, URLs, default
branches, archive state, and fork state.

```bash
gh repo list mikaeltorni --visibility public --limit 1000 \
  --json id,name,nameWithOwner,isPrivate,isArchived,isFork,defaultBranchRef,url > /tmp/seo-github-public.json
python3 scripts/check_scorecards.py --github-inventory /tmp/seo-github-public.json
```

The check reads the saved snapshot. Follow [AGENTS.md](../AGENTS.md) to verify
individual repositories on GitHub before reconciling changes.
