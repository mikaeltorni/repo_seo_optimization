# Antigravity quota-window activation in Agent Command Center

Verified 34 public GitHub repository identities and branches against the
registry on December 10, 2026.

ACC application commit `dea08a4` isolates automatic Antigravity activation
in a temporary native profile with an empty agent body and empty tool and
skill lists. README commit `cf52fd0` documents how the worker starts idle
windows, what context Antigravity still adds, and the optional `acc s`
command. The regular status poll continues to read `agy usage --json`.

The installed Carbon Low and Sonnet 5.5 Low probes each produced one turn,
reported zero thinking tokens, and cleaned up their profiles. Carbon Low
reported 1,951 input tokens and Sonnet reported 3,207. A comparison run with
the stock Carbon Low agent in an isolated home reported 9,224 input tokens.
The regression suite passed 90 tests, and the Antigravity wrapper shell
check passed. The application and README are on the local default branch.
