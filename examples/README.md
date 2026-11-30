# Examples

## three-verdicts.sh

Three experiments in a fresh registry, one for each suggested verdict, plus an experiment left open. The script records results, closes the experiments, lists them, shows one in full, checks the registry, and shows that a hand edit to a recorded suggestion is caught. The registry lives in a temporary directory that the script removes on exit, so the checkout is left as it was.

```sh
cargo build
TOUCHSTONE=target/debug/touchstone sh examples/three-verdicts.sh
```

`TOUCHSTONE` defaults to `touchstone` on `PATH`, so after `cargo install --path .` the script runs as `sh examples/three-verdicts.sh`.

The full output of a real run is in [three-verdicts.out](three-verdicts.out). Every time is passed with `--at`, so a second run prints the same output.

What the run shows, step by step.

1. `exp-a` moves cost down 5 percent and rescue down 2.5 percent, both inside the default 10 percent margin, so its suggestion is keep.
2. `exp-b` moves cost up 20 percent, one regression, so its suggestion is rerun.
3. `exp-c` moves cost up 30 percent and rescue down 25 percent, two regressions, so its suggestion is kill.
4. Closing `exp-d`, which has no result, is refused with `error, experiment exp-d has no result to rest a verdict on` and exit 1.
5. A keep close on `exp-b` naming a successor is refused, since only a rerun verdict records one.
6. `exp-a` closes as keep and `exp-b` as rerun with the successor `exp-b2`. Both agree with the suggestion, so no judge is consulted.
7. `exp-c` closes as keep against a kill suggestion. No judge is named, so the close lands and records the judgment as not consulted.
8. `list` shows all four experiments, with `agrees` false on `exp-c`.
9. `show` prints `exp-c` in full, its opening, its result, and its close with `regressed` naming both measures.
10. `check` finds the registry sound. A copy with the kill suggestion edited to keep fails the check on line 10 with exit 1.
