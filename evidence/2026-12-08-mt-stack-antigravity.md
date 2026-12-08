# MT Stack Antigravity documentation verification

GitHub listed 34 public repositories on 2026-12-08. Individual repository
views matched the inventory and the active public registry.

The following changes are on the local default branches. Public scorecard
judgments remain tied to the published revisions.

| Repository | Local documentation | Verification |
| --- | --- | --- |
| MT Stack | `b2992f6` | Both documented installer dry runs routed the exact component to its owning checkout. The linked installer suite passed. |
| Linux CLI Setup | `a41ced9` | The documented component installed Antigravity 1.5.26 and rejected a corrupt download. Clean-home detection and removal passed. |
| Agent Command Center | `8b6c77d`, `df269cf` | Both named launchers passed startup tests. The live Antigravity probe recognized the selected workflow and reported 24,700 tokens and 5.37 active seconds through ACC. |

The hub's Antigravity section is findable by its product name. It includes
the precise install commands, both launch aliases, and the workflow activation
command. The owner READMEs describe platform requirements and telemetry.
