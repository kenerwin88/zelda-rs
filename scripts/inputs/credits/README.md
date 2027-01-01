# Continuous boot-to-credits regression

Run `python3 scripts/verify_credits.py` from the repository root after building
the parity binary. The default `./scripts/verify_fidelity.sh` runs the parallel
seeded ledger every batch and adds this replay every fifth commit. Use
`./scripts/verify_fidelity.sh --full` before pushing or for high-risk changes
to force both checks. The standalone verifier needs no ledger or local traces.

The stock renderless player starts with blank SRAM and follows 1,536,722
controller inputs without restoring intermediate snapshots. In-game saves,
continues and retries are part of the recording. Two stock runs on
`f7ab89cc3c811daadb69461669ed2da075650e62` agreed at all 155 samples in
`states.jsonl`. A separate trace confirmed the endpoint `41bf9b926555448d`
in credits mode `1a/22`. Checkpoints are zero-based post-input iterations,
every 10,000 starting at zero plus the last input. Inspect the first mismatch
before changing a baseline.

## Coverage at recording time

The adapted recording adds 63,599 inputs to the original route. The original
movie SHA-256 was `598786553340c200ca6297fa1a4d90e7873b9356e763ee7082ccc04b029906da`.
The verifier pins the decompressed adapted movie separately.

Use `gzip -dc scripts/inputs/credits/coverage.tsv.gz > target/credits-coverage.tsv`
to inspect the historical comparison. A and R indicate outdoor areas and
indoor rooms in decimal. Events include location entries, module changes,
dialogue, menu, inventory and balance changes. Positions are in pixels.

- All 1,380 original visit events were paired, with 28 extra visits.
- Of 6,725 original events, 6,387 matched closely, 238 differed in position,
  seven differed in order and 93 were unmatched. There were 309 extra events.
- The unmatched events include 88 balance changes, two menu entries and
  three revival-related transitions. Final rupees were 286 versus 411.
  Bottle three was empty instead of holding its original contents.
- `ending.tsv` lists selected tower transitions and ending phases using
  hexadecimal modes and zero-based frames. All 35 credits phases ran in
  order from frame 1,520,467. The final screen began at 1,533,047, seven
  frames earlier relative to credits start than in the original.

These reports document the baseline. The gate compares sampled state and
does not regenerate the reports or establish continuous audiovisual equality.
