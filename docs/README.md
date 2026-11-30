# How touchstone works

This guide describes what the six commands do, as the code in `src/` implements it. Each section names the function it describes. [CONTRACT.md](../CONTRACT.md) is the full specification.

## The registry

The registry is one JSON Lines file, and its path is the first argument to every command. Each line is one event, and an event is one of three types.

| Type | Written by | Carries |
|---|---|---|
| `opened` | `open` | the experiment id, the time, the source, the proposal, the baseline statement, the baseline measures, the judged list, and an optional default `margin_pct` |
| `result` | `result` | the experiment id, the time, and the measures |
| `closed` | `close` | the experiment id, the time, the verdict, the rationale, the positions it rests on, the suggestion, the regressed and unmeasured names, the judgment, and an optional successor |

Every time is supplied by the caller with `--at`. The registry invents no times. Commands only ever append (`append` in `src/registry.rs`), and no command edits or removes an event already in the file. State is folded from the whole file on every read (`fold`), and nothing is stored beside it.

A closed experiment from a real run is stored as this line.

```json
{"type": "closed", "experiment": "e", "at": "2026-02-03T10:00:00Z", "verdict": "rerun", "rationale": "x", "rests_on": {"baseline": 1, "result": 2}, "suggested": "rerun", "regressed": ["cost"], "unmeasured": [], "judgment": {"status": "not_consulted", "reason": "the verdict and the suggestion agree"}}
```

`rests_on` names the opening and the current result by their one-based line positions in the file.

## The commands

| Command | Does |
|---|---|
| `open` | appends an opening, refused when the id is already open (`open_experiment`) |
| `result` | appends a result to an open experiment, refused when it does not exist or is closed (`add_result`) |
| `close` | appends a close resting on the opening and the latest result, refused when there is no result yet (`close_experiment`) |
| `list` | prints every experiment with its state, verdict, suggestion and judgment status (`list_view`) |
| `show` | prints one experiment with its opening, every result and its close (`show_view`) |
| `check` | re-reads the whole file and names every defect it finds, or prints `the registry is sound` |

`open`, `result` and `close` refuse to write to a registry that already holds a defect, and the refusal names the defects. `list` and `show` print indented JSON, or write it to the file named by `-o` or `--output`. A view refuses to write its document over the registry itself. Writing with `-o` draws a random name for its temporary file from `/dev/urandom`, so on a build for a platform other than Unix the write is refused, and redirecting standard output is the way to save a view there.

## The suggestion

Every close records a suggested verdict beside the closer's own (`suggested_verdict` in `src/registry.rs`). For each measure in the judged list, the latest result is compared with the baseline measure in the measure's direction.

- A measure regresses when it moves the wrong way by more than its margin, as a percentage of the baseline. Moving by exactly the margin is not a regression.
- The margin is the measure's own `margin_pct` in the judged list, then the experiment's `--margin`, then 10.
- When the baseline is zero, a `lower` measure regresses on any positive value, and a `higher` measure never regresses.
- A judged measure missing from the result is listed as unmeasured and does not count as a regression.

| Regressed measures | Suggestion |
|---|---|
| none | keep |
| one | rerun |
| two or more | kill |

The closer's verdict is one of `keep`, `kill` or `rerun`, and it is recorded as given, whatever the suggestion says. A close can name a successor with `--successor`, and only a `rerun` verdict records one. A `keep` or `kill` close naming a successor is refused. Naming a successor does not open it.

## The judge

When the verdict and the suggestion agree, no judge is consulted, and the judgment is recorded as `not_consulted` (`consult` in `src/judge.rs`). When they disagree, the close is in the contested band.

| Contested close | Outcome |
|---|---|
| no `--judge` flag | the close lands, judgment `not_consulted` with the reason `no judge is configured` |
| the judge answers with a choice at or above the 0.6 confidence floor | the close lands, judgment `judged` with the answers and the decision card |
| the judge call fails or its answer is not valid | the close lands, judgment `unavailable` with the reason |
| the judge abstains, or answers below the 0.6 floor | the close does not land, nothing is appended, and the experiment stays open |

`--judge` takes either a path to a judgments file, which replays recorded answers keyed by the lowercase hex SHA-256 digest of the decision card encoded as a JSON string in flighttape's canonical form, quotes and escapes included (`FixtureTransport`), or the word `live`, which runs the call script named by the `JEV_CALL` environment variable (`LiveTransport`). Every refusal that does not need the judge runs before any call is made.

## The check

`check` validates every event's shape and every experiment id, and recomputes the suggestion of every close from the opening and the result it rests on. A recorded suggestion that does not match is named as a defect with its line number, so a hand edit to a recorded suggestion is caught on the next read. An id is never recomputed from the record's contents, so an id swapped consistently through the whole file still passes.

## Errors and exit codes

| Exit | Meaning |
|---|---|
| 0 | the command ran, or the check found the registry sound |
| 1 | a refusal, printed on stderr as `error, ` and the reason, or a check that found defects (`report` in `src/cli.rs`) |
| 2 | the arguments did not parse, with the usage and the parse error on stderr |

A few inputs on which the Python reference implementation crashes exit 1 with nothing printed (`RegError::Crash`).

## Further reading

- [examples/](../examples/README.md) has a script that runs every command against a fresh registry, with its real output.
- The rustdoc for the library is built with `cargo doc --no-deps --open`.
