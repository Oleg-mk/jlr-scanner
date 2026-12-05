# ADR-0045: the interface's contract types are generated from the core

- Status: **Accepted, 2026-12-05**, on the owner's word («робимо»): item 5
  of the queue he set that day, from the day's review.
- Scope: how the types that cross between the shell and the interface are
  kept in step. No operation, no transmit path, no dependency of the
  application, nothing in the library.

## Context

`app-contracts` declares 95 types - every snapshot, request and record the
shell hands the interface. The frontend had 81 of them written again by
hand, in fourteen files, some thousand lines. Nothing compared the two: a
field renamed in the core would have compiled on both sides and shown in a
tester's window as an empty place.

Measured on the day, before anything was replaced: the field names agreed
everywhere - the copy had been kept honestly. What differed was at the
edges. The frontend made errors with values the core never declares - a
category `ADAPTER`, the stages `EXECUTION`, `RESPONSE` and (in a test)
`TRANSPORT` - and with two of its own that are real, `BENCH_FAILED` and
`FRONTEND_COMMAND`, declared nowhere in the core. And twenty-two fields
were optional in the hand-written copy and required by the core.

## Decision

1. **One source.** The frontend's file `contracts.generated.ts` is written
   by `app-contracts` itself from its own types; the frontend's modules
   re-export from it and declare none of those types again. Two types the
   interface names differently are aliases: `VehicleDescription` of
   `VehicleContextInput`, `BatteryRefusal` of `ModuleRefusal`.
2. **Test code only.** The derive (`ts-rs`) is a dev-dependency and exists
   under `cfg(test)`: the application's dependencies are what they were.
3. **The check rides on tests that already run.** A test in `app-contracts`
   compares the committed file with what the types declare and fails while
   they differ, naming the command that writes it anew; another fails if a
   public type of the crate is missing from the file. `cargo test` runs
   both in the preflight and in CI: no new step. The frontend's own type
   check then fails wherever its code no longer fits the contract.
4. **Every value the interface can show is declared in the core.**
   `AdapterErrorCode::BenchFailed` and
   `DiagnosticExecutionStage::FrontendCommand` are added as the interface's
   own - the shell never sends them - and the three invented names are
   replaced with declared ones.
5. **What the hand-written copy held optional stays optional, said in the
   core.** The twenty-two fields carry `#[serde(default)]` in the core and
   were optional in the interface, whose stand-ins and tests build
   snapshots without them. They are generated optional, by an attribute
   beside the field, so the generated types are the hand-written ones and
   no behaviour changes. Making one required later is one line in the core.
6. **Numbers and maps as JSON has them.** A 64-bit integer is a `number`,
   as `serde` writes it; a map of texts is a `Record`.
7. **The guard.** `check-architecture.mjs` forbids the frontend the names
   of the core's internals by substring, and the generated file trips it on
   its own contents (`acknowledgement` holds `knowledge`). That one file is
   exempt from the substring rule and held to a stricter one of its own: it
   may import nothing. Its text cannot be anything but the core's, by
   decision 3.

## What this does not decide

The commands themselves - their names and arguments - are still written on
both sides; a wrong command name fails at run time, not at build. Whether
the fields of decision 5 should be required is left to the day one of them
matters.

## Built, 2026-12-05 - `IMPLEMENTED` / `FIXTURE_TESTED`

95 types generated; 81 hand-written declarations in fourteen files replaced
by re-exports, about nine hundred lines fewer. The frontend's type check
went from 125 errors after the replacement to none: 38 from the map type
(decision 6), 74 from the optional fields (decision 5), the rest the
invented values (decision 4). The interface's 169 tests and the workspace's
tests pass unchanged but for the one fixture that used `TRANSPORT`. Shown
once by hand: a field renamed in the core fails the test with the command
to run.
