# Working in zelda3-rs

## CodeGraph

When the repository has a .codegraph/ directory, use codegraph_explore or
`codegraph explore` before searching or reading code to locate or understand it.
Otherwise skip CodeGraph.

## Required verification for every improvement

Run `./scripts/verify_fidelity.sh` after each improvement, before committing
or reporting it complete. Rerun it if the implementation changes. Confirm
step 7 passes the parallel full ledger across all 749 segments and 1,473,123
frames with the palette audit enabled and all golden hashes matching.

Use `--quick` only for intermediate feedback. A skipped, missing, interrupted
or failing ledger leaves verification incomplete. Report the blocker or
mismatch and investigate it. Never refresh golden values just to pass.

Prefer readable modern Rust. Preserve player-visible timing, particularly
dialogue cadence and transitions. Add targeted checks for timing changes
because the ledger samples rendered frames.
