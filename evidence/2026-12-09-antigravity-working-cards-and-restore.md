# Antigravity working cards and login restore

Reconciled 34 public GitHub repository identities and default branches
against the registry on December 9, 2026.

Agent Command Center's local README commit `c8d8482` documents working
Antigravity cards in the AFK dashboard, pending approvals in Awaiting answers,
and exact-conversation restore via `acc sessions attach SESSION_ID` or the
login service. The existing `AGENT_COMMAND_CENTER_SESSIONS_RESTORE_ON_BOOT`
setting accepts a comma-separated harness list, `1` for all eligible
harnesses, or `0` to disable bulk restore.

The local application commits are `19ed29b` and `002c19e`. Installer repair
`caedf98` supplies the Antigravity status bridge to standalone component
installs. The affected application and installer suites passed 811 tests.

The installed dashboard rendered a card during a live Antigravity turn and
removed the card on completion. The installed login command ran against an
isolated tmux server and resumed the requested native Antigravity conversation
with only Antigravity selected. The local harness refresh preserved the
Antigravity-only setting. These changes are on the local default branch.
