# Antigravity quota refresh at startup

Reconciled 34 public GitHub repository identities and default branches
against the registry on December 10, 2026.

| Owner | Application commit | README commit |
| --- | --- | --- |
| Linux Taskbar Agentic Coding CLI Status Bar | `4bc8d39` | `16f6e1e` |
| Agent Command Center | `a283149` | `9b545bb` |

The poller can retry unavailable Antigravity readings after ten seconds
and refreshes successful readings on a one-minute cadence. A public poll
regression covers startup failure, recovery and the successful cooldown.
The Rust suite passed 356 tests and the installer passed 112 checks.

ACC documents the `acc-afk-status` command and the automatic AFK dashboard.
The enabled Antigravity row reports a pending refresh or failed read until
current quota values are available. The AFK and hotkey suite passed 152
tests. The installed dashboard rendered both startup states and all four
real quota windows on a hidden Tk canvas. Both services were restarted
and confirmed active. The source and documentation are on local default
branches.
