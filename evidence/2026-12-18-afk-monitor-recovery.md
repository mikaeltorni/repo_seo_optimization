# Agent Command Center window recovery after standby

On December 18, 2026, the public inventory and individual GitHub repository
views matched all 35 registered public projects. The Mt_stack entry for
linux_agent_command_center matches GitHub ID `R_kgDOSlSPLA`.

Local README commit `c06935e` documents how `acc-afk-indicator --watch`
returns displaced terminal and application windows after GNOME X11 monitor
standby. It covers the 20-second recovery period and system Python dependencies.

Local fix `a137ab5` passed 176 AFK checks. On an isolated Mutter 46 desktop,
the watcher returned Kitty and Xmessage to their original frames after two
simulated display interruptions. Both commits are on local master.
