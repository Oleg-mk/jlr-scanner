# ADR-0036: Stage 2 begins — the service mode, the extended session, and the first write

- Status: **Accepted, 2026-09-18** — drafted for the owner's review the same
  day and accepted on his word after reading it («ок, коміть»). The first
  commit of stage 2 cites it.
- Decision: stage 2 of `ROADMAP.md` — service functions — is authorised by
  the owner ("переходимо до 1.2 кроку", 2026-09-18) and is built in four
  steps, one operation class at a time, in the order of the smallest blast
  radius first: **clear the fault codes** (1.2.0), **run a routine** (1.2.1),
  **drive an actuator** (1.2.2), **change an adaptation** (1.2.3). Every
  operation exists in the interface only inside a **service mode** the
  person switches on for the session, asks for its own confirmation, runs
  in the **extended diagnostic session** the data requires and leaves it,
  and is written into the report with what it changed. Each step loosens
  the architecture guard for exactly its service, in the commit that adds
  the operation, and amends this record with what was built.
- Reason: stage 1 is built and its theory closed on our side (the owner,
  2026-09-17: "з нашого боку закрита умовна теорія"); `ADR-0035` put the
  other half of SDD's module catalogue into the library and drew every
  operation into its class without sending one. What separates the product
  from SDD's service functions is now mechanics and consent, not knowledge,
  and both can be built at the desk and run in on the bench.
- Consequence: the product gains its first operations that change what a
  module holds. `SAFETY_BOUNDARIES.md` gains a row per operation, the
  `uds`, `ds2` and `kwp2000` crates gain the constructors they were kept
  without, `uds-execution` gains a prepared **service** transaction beside
  the read-only one, the live path takes only that, the bench answers the
  new services, and the version turns 1.2.x — installers that go to the
  owner alone (until 2026-10-12, when the owner made 1.2.x the testers'
  line too; see the amendment of that date).

## Context

What the library says (`ADR-0035`, measured 2026-09-16): 2,294 writeable
identifiers, 124 controllable, 8,095 routine records over 253 distinct
numbers. Every writeable and controllable identifier names `session_03`,
the extended diagnostic session; 33 writeable ones also allow the default
session; nothing is writeable or controllable in the default session alone.
628 writeable identifiers, 24 controllable and part of the routines stand
behind a security level. Routine `0x0202`, the on-demand self test that
`ADR-0032` lists with SDD's own words and timings, appears 1,528 times;
`0x0404`, VIN Learn, 1,308 times.

What the code says today. `crates/uds` constructs `0x10`
DiagnosticSessionControl and `0x3E` TesterPresent already — for the
simulator and the tests — and constructs no `0x14`, `0x31`, `0x2F` or
`0x2E`. `crates/ds2` has no clear-fault request (`0x05`) and
`crates/kwp2000` no `0x14`. `crates/uds-execution` knows one intent,
`ReadOnlyUdsIntent`, and one class, `TransactionSafetyClass::ReadOnly`.
`scripts/check-architecture.mjs` fails the build when the Mongoose live UDS
path names `diagnostic_session_control`, `tester_present`, `RoutineControl`,
`WriteDataByIdentifier`, `SecurityAccess` or `EcuReset`; when the K-line
paths name `clear_fault`, `start_diagnostic_session`, `routine_control` or
`security_access`; and when the interface carries a field for a CAN
identifier, a service or a DID. `SAFETY_BOUNDARIES.md` says an operation
not in its table does not exist, and adding one means adding it there with
its class in the same change.

What the owner decided on 2026-09-18, on the plan put to him:

- the class of clearing the fault codes is `SERVICE_ROUTINE`;
- the 1.2.x builds go to him alone, as a separate installer, and he uses
  one only after his own tests of the 1.1 line;
- the wording and the term of the service mode's consent are left to this
  record ("ти такий автор як і я");
- clearing codes over K-line belongs to the first step, not a later one.

## Decision

1. **Stage 2 is authorised and staged.** Four steps, four versions:

   | step | version | operation | service | class |
   | --- | --- | --- | --- | --- |
   | 1 | 1.2.0 | clear the fault codes | UDS `0x14`; DS2 `0x05`; KWP2000 `0x14` | `SERVICE_ROUTINE` |
   | 2 | 1.2.1 | run a routine, the self tests first | UDS `0x31` | `SERVICE_ROUTINE` |
   | 3 | 1.2.2 | drive an actuator, and give it back | UDS `0x2F` | `VOLATILE_CONTROL` |
   | 4 | 1.2.3 | change an adaptation; named resets where SDD's procedure is known | UDS `0x2E`, `0x31` | `PERSISTENT_CHANGE` |

   Each step is one operation class entering the product, with its row in
   `SAFETY_BOUNDARIES.md`, its record in the bundle, its answer on the
   bench and its amendment here. A step does not start before the one
   before it is on the bench end to end.

2. **The service mode.** Stage-2 operations exist in the interface only
   while a switch the person turned on for this session is on. The switch
   is off on every start and on every new session; it is never remembered.
   Turning it on shows one consent text and takes one acknowledgement; while
   it is on, a band in the header and the footer says so in the interface
   language, the way the bench band does, so the state of the application
   is never hidden. The consent, in English (Ukrainian and Russian follow
   the same words):

   > *Service mode lets this application change what a module holds:
   > clear its fault codes, run its routines, drive its outputs, change its
   > adaptations. Each operation will ask you again, one at a time, and is
   > written into the session report with what it changed. This application
   > undoes nothing by itself. The car stands still, the ignition is on and
   > the engine is off unless a procedure says otherwise. What follows is
   > your decision for the car in front of you.*

   Once per session, not once per launch: a session is one car or the
   bench, and the consent is about that car. The bench allows the mode; on
   the bench every operation is answered, recorded, marked `SYNTHETIC`, and
   writes nothing to disk (`ADR-0020`).

3. **One confirmation per operation.** Before anything is sent the
   interface states the module (its mnemonic and SDD's name), the operation
   by name, its class, what will change, the preconditions the data carries
   in SDD's own words where it has them, and what to expect afterwards. The
   confirming control names the operation ("Clear the codes of PCM") and
   never holds the focus by default; cancelling is the plain way out. The
   one collective confirmation is "clear the codes of every surveyed
   module", which lists the modules it will ask, and even that asks each
   module in turn and records each answer.

4. **The extended session is opened, held, and left.** An operation whose
   data requires `session_03` opens it on its module with `0x10 03`, keeps
   it with `0x3E` TesterPresent while the operation runs, and returns the
   module to the default session with `0x10 01` when the operation ends,
   fails, or is stopped. A session is never left open after an operation,
   and never opened for a read. The clear over UDS is tried in the default
   session first, as ISO 14229 allows, and repeated in the extended session
   only on `serviceNotSupportedInActiveSession`.

5. **The record.** Each operation kind is a field of the session bundle
   with its own schema id, operation name and class, as the reads are:
   `dtc_clears` / `prowlone.dtc-clear` / `DTC_CLEAR` first. A row carries
   the module, the operation, the class, the answer (positive, or the
   negative response code by name), the time, and what changed — for a
   clear, the codes read before and the codes that answered after. The
   interface's raw bytes never enter a row: the request is built from the
   plan as every read is. `report-intake` accepts the new kinds and the
   readable report gains a section, "Service operations", with the worth of
   each row said beside it.

6. **The guard is loosened one service at a time, visibly.** The commit
   that adds an operation rewrites the rule that forbade its constructor
   into a rule that requires it: the live path may send the service only as
   a `PreparedUdsService` — a new type in `uds-execution` beside
   `PreparedUdsTransaction`, carrying a `TransactionSafetyClass` other than
   `ReadOnly`, a target resolved from the plan, and the session the data
   requires — and the K-line path only as its own prepared service. The
   rules that keep the interface from naming a CAN identifier, a service or
   a DID stay. The rules on `knowledge` and `sdd-ingest` stay. `SecurityAccess`,
   `RequestDownload`, `TransferData` and `EcuReset` stay forbidden
   everywhere: the first three are `FORBIDDEN_PROGRAMMING`, and a reset can
   leave a module in a state this product cannot bring it back from.

7. **What is behind security stays behind it.** JLR's seed-and-key
   algorithms are JLR's; this project does not take them and does not
   reverse them. The 628 writeable identifiers, 24 controllable ones and
   the routines that name a security level are listed, as `ADR-0035`
   lists them, as "behind a security level — not available", in every
   step of stage 2. This is the one wall stage 2 does not move.

8. **Prudence about the first car.** No operation of this product has met a
   vehicle. The first write on a car is the owner's, on a car of his
   choosing, after at least one read session on a real car has been
   reported (M6). 1.2.x installers are built by the same CI as every build
   and are not handed to testers; the testers' line is `release-1.1`,
   branched from `v1.1.0` on 2026-09-18, where a 1.1.1 can be made if they
   need one.

9. **Step 1, the clear, in full.** The operation is offered for a module
   whose fault codes were read in this session — the codes are then already
   in the bundle, and clearing erases nothing the report does not keep.
   UDS: `0x14` with the group `0xFFFFFF`, all codes. DS2: the clear-fault
   request `0x05`, in the framing `ADR-0029` already speaks. KWP2000:
   `0x14`. After a positive answer the module's codes are read again and
   shown, so what returned at once is seen for what it is — a fault that is
   present, not a fault that was missed. A negative answer is shown by its
   name and recorded. On the bench a module's fault list empties for the
   rest of the session, and the scenario's faults return with the next
   connection, so the same picture can be shown twice.

10. **Steps 2 to 4 in outline**, each to be detailed in its amendment
    before its code:

    - *Routines.* The on-demand self tests first: `0x31` start, stop and
      request-results for routine `0x0202` on the modules that declare it,
      with SDD's timings and instructions on the confirmation. A result is
      shown as the bytes it is, with the reason, until the pack that
      describes results is read (`ADR-0032` left that undecided). Routines
      that name a security level, `0x0404` VIN Learn, and the routines
      that open a gateway (MOST, SUB_CAN1, NGI) are excluded; the gateways
      are their own decision, because they change the network.
    - *Actuators.* The 100 controllable identifiers without a security
      level, with the control parameters the data names for each. Control is
      returned to the module on stop, on timeout, and when the session ends,
      without asking. The same identifier is read alongside (F15) so the
      effect is seen. The bench reflects a command in its next readings.
    - *Adaptations.* Two halves. A write to one of the 1,666 writeable
      identifiers without a security level, in the engineering level
      `SAFETY_BOUNDARIES.md` already names: the identifier is read first and
      its original kept in the record, the new value is typed in the
      identifier's own encoding and shown decoded before it is sent, and
      reverting to the original is offered. Named procedures — service
      interval, DPF, brake bleed, EPB, TPMS, steering angle — only where
      SDD's own procedure has been read into a validated sequence with its
      preconditions; those procedures are not in the library today, so that
      is a knowledge step first, and until it is done there are no such
      buttons. Fail closed.

## What this does not decide

- It does not touch `ADR-0005`: firmware, VBF, bootloader, keys, immobiliser
  and security programming stay outside the product. Stage 3 is not
  opened by this record.
- It does not claim any operation works on a car. A declaration in SDD's
  catalogue is `documented` evidence; a module's answer on a car is
  `VEHICLE_CONFIRMED`, and no car has answered anything yet. The bench proves
  the software, never the car (`ADR-0020`).
- It does not decide the results format of the self tests, the gateway
  routines, or any named service procedure. Each returns here as an
  amendment with its own evidence.

## Consequences

The first commit of stage 2, in one piece, is step 1:

- `crates/uds`: `UdsRequest::clear_diagnostic_information(group)`, the
  typed positive response `0x54`, the negative codes by name.
- `crates/ds2`, `crates/kwp2000`: the clear-fault request and its answer,
  and nothing else new.
- `crates/uds-execution`, `crates/kline-execution`: `ServiceIntent`,
  `TransactionSafetyClass::ServiceRoutine`, `PreparedUdsService` and
  `PreparedKlineService`, prepared from the same plan the reads use, with
  the session the data requires.
- `crates/mongoose-jlr`: `execute_prepared_uds_service` and its K-line
  twin, holding the session as decision 4 says; the guard's rules on
  `uds_live.rs` and the K-line files rewritten from "never names it" to
  "takes it only prepared".
- `apps/scanner/src-tauri`: the service mode as a property of the session,
  a `dtc_clear_service`, the commands to switch the mode and to clear, the
  `dtc_clears` field of the bundle, the report's section.
- `crates/report-intake`: accepts `dtc_clears`.
- `crates/bench-vehicle`: answers `0x10`, `0x3E`, `0x14`, DS2 `0x05`,
  KWP2000 `0x14`; a clear empties the module's faults for the session.
- The interface: the switch and its consent, the band, the button under a
  module's fault codes while the mode is on, the confirmation, the result
  and the re-read, the "clear every surveyed module" sequence, the report
  section — in three languages.
- `SAFETY_BOUNDARIES.md`: `SERVICE_ROUTINE` gains its first operation;
  `ROADMAP.md` F12 is written as built; `CURRENT_STATE.md`;
  `CAPABILITY_MATRIX.md` row "Clearing codes" becomes built; this record
  gains its first amendment; the version turns 1.2.0.
- Tests: the constructors and answers in the crates; the bench end to end —
  mode on, codes read, confirmation, clear, re-read, the record marked
  `SYNTHETIC`, the file refused; the interface — nothing of stage 2 visible
  with the mode off, the consent once, the confirmation naming the module,
  the guard on every commit.

## Precedent

`ADR-0012` made a read a prepared transaction the interface cannot forge;
`ADR-0020` made the bench answer the software before any car; `ADR-0022`
made a repeated read record every sample; `ADR-0035` listed what a module
accepts and sent none of it. Stage 2 is those four rules applied to a
write: prepared, run in on the bench, recorded, and listed before it is
sent.

## Amendment, 2026-09-18: step 1 built

Built the day the record was accepted, on the branch `stage-2`, so the
owner's running window was not restarted under him. What the decision said
and what the code does met in these places:

1. **The session (decision 4).** The clear is short enough to need no
   TesterPresent: the whole sequence — the clear, and where the module asks
   the session opened, the clear again, the way back — runs well inside the
   five seconds a module keeps a session without one. The keep-alive is
   therefore not sent for the clear; a routine that runs longer (step 2)
   adds it. The way back is sent whatever the clear answered, and a module
   that fell silent on the way back has left the session on its own timer.
2. **The K-line (decision 9).** DS2 `0x05` and KWP2000 `0x14` exist, are
   prepared on the same line the fault-memory read uses, and the bench
   answers both; the end-to-end test proves the UDS path on the bench, the
   K-line path is proved at the crate level. A serial protocol has no
   session to open.
3. **The collective confirmation (decision 3)** — "clear the codes of every
   surveyed module" — is not in this commit. The per-module clear is
   complete; the sequence over the surveyed modules, with its one
   confirmation listing them, follows in a later commit of the step.
4. **The record (decision 5).** `dtc_clears` carries the read that found the
   codes (`before`) and the read made after (`after`) whole, beside the
   codes themselves, the answer, the session and every exchange.
   `report-intake` takes the two reads as reads under
   `dtc_clears[n].before` and `.after`, and the clear itself as nothing: an
   action is not evidence about a route.
5. **The guard (decision 6).** Rewritten one rule at a time: the live UDS
   read's body is read and may name no session control; the service reaches
   the adapter only as a `PreparedUdsService`; the DS2 and KWP2000 crates
   have three and four constructors; `ServiceUdsIntent` has one variant and
   `ServiceKlineIntent` two; `SecurityAccess`, `RequestDownload`,
   `TransferData`, `InputOutputControl` and `EcuReset` stay forbidden in the
   live path.
6. **The bench.** Half its modules, by the parity of their family's hash,
   refuse the clear in the default session with `0x7F 0x14 0x7F` and accept
   it in the extended one, so both paths of decision 4 run on every commit;
   a cleared module holds no codes for the rest of the session, and the
   scenario's codes return with the next connection.
7. **Beside the step:** a Windows checkout gave the shell scripts carriage
   returns and the Linux container refused them; `.gitattributes` now pins
   `*.sh` to LF.
8. **The bands (decision 2) are withdrawn.** Built as decided, seen on the
   owner's screen, and refused the same day: «дві червоні полоси зверху і
   знизу роблять абсурд». The state of the mode is said by the switch
   itself, red while the mode is on, and by the lamp in the corner, red
   with it. Nothing else about decision 2 changes: one consent, off on every
   start and every new session, never remembered. (2026-12-20: the lamp in the
   corner is withdrawn, `ADR-0047` amended; the switch says it, red metal with
   a white lamp in it, and the list of steps has the step of the operation.)

The version turns 1.2.0 with the owner's word, and the installer goes to him
alone (decision 8).

## Amendment, 2026-09-19: the collective clear, and step 1 accepted at the screen

- The owner walked the service mode and the clear in the running window and
  accepted the flow he had judged illogical the evening before: «ми
  виправили всі мої зауваження, все тепер логічно». Then, on his word
  («роби»), the one thing the built note had left for a later commit.
- **The collective confirmation (decision 3) is built.** Under the list of
  what the car answered — the modules the check found codes in — the mode
  offers "Clear the codes of all *n* modules". The one question lists every
  module it will ask with its name and its count of codes, says how many
  codes will be erased from how many modules, repeats the low-battery line
  where there is one (`ADR-0030`), and the confirming control names the
  operation and the count. Then each module is asked in turn, in the order
  of the list, and each answer is its own record — the shell knows no
  sequence, only clears, and `dtc_clears` grows by one per module. A
  refusal or a failure of one module does not stop the rest; what each came
  to is said under the list when the sequence ends, and a module whose codes
  returned at once stays on the list, because the list follows the read
  made after the clear. Tested in the interface over two modules, and on
  the bench in the whole-stack test, which now clears two modules in turn
  — one over CAN, one over the K-line — and finds two records.
- **The K-line clear is on the bench end to end.** The built note of
  2026-09-18 had it at the crate level; the whole-stack test now reads
  `DS2MOD`'s fault memory over the serial line, sends DS2 `0x05` down the
  same line, reads the memory again empty, and records the clear with no
  session, as a serial protocol has none. KWP2000 `0x14` stays at the
  crate level: the synthetic fixture has no KWP2000 module.
- Nothing else of the step moves: the per-module clear, the session, the
  guard and the record are as the amendment of 2026-09-18 says; no
  operation has met a car. With this the step is on the bench end to end,
  which decision 1 asks of a step before the next begins; the version
  turns 1.2.0 with the owner's word, given the same day.

## Amendment, 2026-09-19, evening: step 2 begins — the on-demand self test

- Status: **Accepted, 2026-09-19** — on the owner's word («робимо за твоїм
  порядком, це буде 1.2.1»), after step 1 was accepted at the screen and
  released as 1.2.0. Written before the code, as decision 10 asks.

### What the data holds

Across the 22 programmes of the owner's library, one context each: 491
modules declare routine `0x0202` in their index, and 391 carry the
on-demand self test's screens from the ODST pack (`ADR-0032`) — SDD's own
instructions, the time the test runs and the longest SDD waits for it. The
owner's X250 has 19 and 23 of them. Every `0x0202` the index declares
requires `session_03`; none names a security level. The index and the
pack say nothing of a routine option record and nothing of what the
result bytes mean (`ADR-0032` left the results pack undecided).

### What changes — decision 10, detailed

1. **What is run.** Routine `0x0202`, the on-demand self test, and no
   other routine in this slice. It is offered on a module only where two
   records agree: the module's index declares `0x0202` (with its session,
   and no security level), and the ODST pack gives this car a screen for
   the test, with its time and its timeout. A test the index declares
   without a screen, or a screen without the index, is listed as before
   and not run: the product does not know how long it runs. `0x0404` VIN
   learn, the routines that name a security level and the routines that
   open a gateway are not run, as the outline said.

2. **How it is run: opened, held, asked once, left.** The extended session
   is opened with `0x10 03` first — the data requires it for every
   `0x0202` — then `0x31 01 02 02` starts the test with no option record,
   because the data names none; a module that refuses the length says so
   by name and that refusal is the record. The session is then held with
   `0x3E` while the test runs — the form that is answered, so every
   keep-alive is on the record — one per step and a step at most every
   two seconds, the standard's five-second server timer being what it is. When the data's time has run, `0x31 03 02 02` asks for the
   result once. The run ends with `0x10 01` — on the result, on a refusal,
   on the person's stop (`0x31 02 02 02` first), on the data's timeout, or
   on an adapter error — and a session is never left open, as decision 4
   says. Each step is one request and one answer over the adapter, taken
   and released as the live read takes it (`ADR-0022`, decision 4), so a
   stop or a disconnect gets through between two of them.

3. **The result is bytes; the codes are what the test says.** What the
   module answers to the request for results is shown as the bytes it
   is, with the session it came in and the plain statement that this
   library does not describe them. Nothing is inferred from them: not
   "passed", not "failed". A negative answer is shown by its name and
   recorded. What the test found is said the way SDD's own screens say
   a self test works — the module runs its monitors now and logs what
   it finds — so once the run has ended, completed, stopped or timed
   out, the module's codes are read again through the read this product
   always uses, as they are after a clear; what the test logged is a
   code that is there now and was not in the last read before it, and
   both reads travel with the record. A refusal at the start ran
   nothing and reads nothing (amended the same night, on the owner's
   question at the screen: «і про що самотест говорить нам?»).

4. **The confirmation.** One question per test, naming the module and
   the test, carrying SDD's own instructions for this car in the help
   language, the class `SERVICE_ROUTINE`, how long the test runs and the
   longest the tool waits, and the low-battery line where there is one
   (`ADR-0030`). The confirming control names the operation — "Run the
   test {name} on {module}" — and never holds the focus by default. The
   interface offers it inside the service mode only.

5. **The record.** `routine_runs` / `prowlone.routine-run` / `ROUTINE_RUN`,
   class `SERVICE_ROUTINE`: the module, the routine and the test's
   identifier and name, the session, every exchange in order — the opening,
   the start, each keep-alive, the request for results, the way back — the
   answer to each by name, the result bytes, how long the run took, and
   how it ended: completed, refused, stopped, timed out, or failed.
   `report-intake` accepts the kind and takes nothing from it as evidence
   about a route: a run is an action. The readable report's "Service
   operations" lists it.

6. **The guard, loosened for exactly this.** `uds` gains the one
   constructor `routine_control`, and `uds-execution` the one intent
   `RoutineControl`, whose routine is a closed type with one value,
   `0x0202`; the rules that forbade the word become rules that require the
   constructor, the intent and the closed set, and the intent count the
   guard checks goes from one to two. The keep-alive is the executor's,
   inside the service sequence, as the session opening already is: the
   read path still may not open a session or send a keep-alive, and
   `uds-execution` still may not name either. `SecurityAccess`,
   `RequestDownload`, `TransferData`, `InputOutputControl` and `EcuReset`
   stay forbidden everywhere.

7. **The bench.** `SYNTHMOD` declares `0x0202` in the synthetic index and
   has its screen in the synthetic ODST. The bench answers the start in
   the extended session and refuses it in the default one; answers the
   request for results with a fixed status record; answers the stop; and
   takes the keep-alive as it does. The whole-stack test runs the test on
   the bench end to end and finds the record.

8. **Not in this slice.** Any other routine identifier; running several
   tests in one go; a meaning for the result bytes; the self tests of
   K-line modules, which the data declares as no routine. Step 3 and step
   4 remain the outline of decision 10.

The version turns 1.2.1 with the owner's word, once the slice is on the
bench end to end.

### Built, 2026-09-19, the same evening — `IMPLEMENTED / FIXTURE_TESTED`

- *The constructors.* `uds` gained `routine_control(sub_function, routine)`
  and the typed answer; `uds-execution` the intent `RoutineControl` over the
  closed type `StageTwoRoutine`, one value, `SELF_TEST_ROUTINE = 0x0202`,
  and the closed set `STAGE_2_ROUTINES` the guard reads; two ways of using
  the session, `OpenAndHold` for the start and `KeepAliveThenLeave` for the
  results and the stop. The executor holds the session between steps with
  `0x3E` — the positive-response form, so every keep-alive is on the record
  — through `execute_prepared_uds_keep_alive`, the one new entry of the
  adapter. The guard's rules that forbade the word became rules that
  require the constructor, the intent, the closed set and the count of two.
- *The shell.* `RoutineRunService` prepares the three steps from the plan
  the read uses, refuses before anything is sent where the two records do
  not agree, and steps the run by its clock and the data's time; four
  commands, `start_routine_run`, `routine_run_step` (gone since the amendment
  of 2026-12-05), `stop_routine_run`,
  `get_routine_run_state`; the record `routine_runs` with every exchange
  and its answer by name; `report-intake` accepts it and takes nothing.
- *The bench.* `SYNTHMOD` declares `0x0202` and, since this evening, has the
  test's screen in the synthetic ODST (three goldens moved with it); the
  bench answers the start in the extended session and refuses it in the
  default one, answers the results with `00 A5 5A`, the stop, and the
  keep-alive. The whole-stack test runs the test end to end and the
  run-time guard's list of services seen on the bus gained `0x31` and
  `0x3E` and nothing else.
- *The interface.* One key under a runnable test in the module panel,
  inside the mode; the question; the run stepped every second; the outcome
  in every state; the readable report's "Self tests run". Tested through
  the whole interface with a recording client.
- *The codes after the run (decision 3, amended).* Once a run has ended
  the shell reads the module's codes again, keeps them in the snapshot
  and the record beside the codes held before, and says on its own
  which are new; the interface lists them under the answer as "What the
  test found"; `report-intake` takes the two reads as reads. The
  whole-stack test reads again on the bench and finds both reads in the
  record.
- Nothing has met a car. The version turned 1.2.1 on 2026-10-01, when the
  owner asked for both builds made anew («роби обидві збірки, оновлюй
  їх»).

## Amendment, 2026-10-12: 1.2.x goes to testers

Decision 8 kept the 1.2.x installers from testers: the first write on a car
was to be the owner's, on a car of his choosing, after a read session on a
real car had been reported, and the testers' line was `release-1.1`. Its
premise did not hold. The owner's own car is not a test car — closed on
2026-09-01 and not reopened — and no report has come from the club testers,
who have held stamped libraries since September; so under decision 8 no
operation of stage 2 would ever meet a car, and stage 1 itself has no
report from one: the club's copies were connected to cars, the owner says,
but nothing they read has reached the project. On 2026-10-12, proposing to look for testers beyond the club on an
owners' forum, the owner decided to give them the current line: «я даю 1.2.х
і роблю відповідне попередження про роботу з запису в авто на свій страх і
риск».

1. **1.2.x is the testers' line.** `release-1.1` stays as it is and is no
   longer built for testers. A tester receives the same installer as the
   owner.
2. **The warning is the owner's, given with the build.** A write to the car
   is at the tester's own risk, and the owner says so in the message that
   offers the build. Inside the application the service mode's consent
   (decision 2) already says what the mode can change, that the application
   undoes nothing by itself, and that what follows is the person's decision
   for the car in front of them — in the three languages of the interface,
   on every start and every new session, never remembered — and every
   operation asks again and is written into the session report. The owner
   judged that enough and asked for nothing more on the screen: «ми не в
   дитсадку».
3. **No second gate.** An unlock of the service mode per tester, carried by
   the library's stamp, was put to him and declined: whoever means to speak
   badly of the product can do so without connecting at all, and after a
   warning any accusation is the accuser's own («любе звинувачення це як
   розписування в своєму косякові»).
4. **The tester guide says what the build does.** It no longer says the
   application only reads; it describes the service mode and its
   operations, that they are used at the tester's own risk, and that on the
   tester's car they run for the first time — not that they have met no
   car, which the first tester would make untrue (the owner, the same day).
5. **Nothing else of this record moves.** The class `SERVICE_ROUTINE`, the
   consent, the question per operation, the guard, and the wall around the
   security levels (decision 7) stand as they were.

The first write of this product on a car will most likely be a tester's, on
their own decision, and the session report will hold it. No operation has
met a car yet.

Beside it, two facts for the record. The installers are published on the
public repository's Releases page from 1.2.3 on, the owner's word the same
day; the library never is. And the version column of decision 1 was a plan:
1.2.2 and 1.2.3 went out on 2026-10-03 carrying other work (SDD's Russian
names in every row; the lamp beating as the owner's car's button does), so
steps 3 and 4 take the numbers after them.

## Amendment, 2026-11-28: step 2 widened — the resets a module declares, from a reviewed list

- Status: **Accepted, 2026-11-28** — written first, on the owner's word
  («так, починай з поправки до ADR-0036»), before any code, as decision 10
  asks; accepted the same day («приймаю»), with his reading confirmed: the
  table is returned to as the work needs — an entry added or removed is one
  line of it with its date, not a new record.

### Context

The L322 tester (issue #1) asked, with his car at a workshop and a session
on it two weeks away, whether the product will run SDD's `Clear adaption
values` on his gearbox's TCM. The owner's reasoning the same day: nothing
stops stage 2 from going on at the desk, and a car to correct on arrives in
two weeks. Step 2 as built runs one routine, `0x0202`, and only where the
ODST pack gives it a screen. This amendment widens it by one class of
routine — the ones that make a module forget a learned value, a counter or
a record — and nothing else.

What the data holds, read on 2026-11-28 from the current export
(535,920 records): **8,095 routine declarations over 1,610 module contexts,
253 distinct identifiers, 323 distinct names**, every one `service=0x31`;
`session=03` in 8,089 of them and `01` in six (gearbox routines of a few
TCMs); **no security level on any** (`mdx.rs` found none in the corpus);
**no run time on any** — `MAX_ROUTINE_RUN_TIME` is empty in every record,
so the only routine the data times is the self test, through its ODST
screen; `restart_while_running=yes` on 47. And one fact that shapes the
rule: **an identifier alone names nothing.** `0x4013` is `Clear adaption
values` on a TCM and `Oil change reset` on a PCM; `0x400D` is an air
conditioning adaption clear on a PCM and a compressor protection counter on
an HVAC; `0xDC02` is `Voltage Override` on one module and `Oil change
reset` on another; `0xF001` is `Open tailgate` on a tailgate module and
`Telematics operational mode` on a TCU; `0xF002` is `Close tailgate` and,
on one TCM, `Clear Adaptations`. The name in the module's own record is
what identifies a routine; the number is its address.

The 253 include what this product must never send: `VIN learn` (`0x0404`,
1,308 declarations), key programming and erasure, immobilisation,
security initialisation and PATS access (`0x0401`, `0x301E`, `0x301F`,
`0x716B`–`0x717E`, `0x8004`, `0x2022`, `0x2044`, `0x2045`, `0x6045`–`0x6049`,
`0x800D`), software update and programming (`0x2036`, `0x020D`, `0x716E`),
EEPROM and data-flash erasure (`0x0408`, `0x3003`, `0xDC01`), plant and
build modes, central configuration (`0x0E00`–`0x0E0B`), and a hundred
routines that move, energise, prime, deflate, deploy, apply or release
something. "Every routine the module declares" cannot be offered; a list
reviewed by name can.

### Decision 11

1. **What is run.** A routine is offered on a module only where two things
   agree: the module's own index record declares the identifier for this
   car, and **the pair (identifier, name as the record writes it)** is in
   the reviewed table below — the name compared with case and surrounding
   whitespace ignored. A declaration whose name is not in the table under
   that identifier is listed in the module panel as before and not run.
   The self test keeps its own rule (decision 10) and its own mechanics.

2. **The reviewed table, first filling: resets.** Routines whose name says
   the module forgets a learned value, a counter or a record; none moves
   anything, none takes a parameter, none names a security level.

   | Identifier | Names covered (as the data writes them) | Declared by |
   | --- | --- | --- |
   | `0x0402` | Adaption data clear; Clear Self-learning Data; Clear Pre-Adaptations | RGTM, RGTMB, SPMA, SPMB, TCM |
   | `0x0403` | Clear flight recorder data; Erase flight recorder data; Erase Data Record | PCM, AWDCM, RDCM |
   | `0x0406` | Reset All Adaptions; Clear adaption values; Adaption Clear | PCM, DSM, DDM, PDM, HCM, PSM, RLSM, RRSM, CRTM |
   | `0x0413` | Clear Adaptations; Clear adaptation | TCM |
   | `0x201A` | Reset of battery monitoring data | BCM, FLM |
   | `0x205E` | Ignition counter reset | BCM |
   | `0x304C` | Reset Disc wear protection | ABS |
   | `0x400D` | Air conditioning system adaption clear; Reset AC compressor protection counter | PCM, HVAC |
   | `0x400E` | Clear flight recorder data | PCM |
   | `0x400F` | High pressure fuel system adaption clear | PCM |
   | `0x4013` | Clear adaption values; Clear Adaptations; Oil change reset | TCM, AWDCM, TCCM, PCM |
   | `0x4024` | Oil Change Reset; Oil change reset; Service interval reset | IPC, PCM, PDM, TCM |
   | `0x4026` | Reset DPF pressure sensor adaptation value | PCM |
   | `0x402C` | Reset Fuel Mass Observer | PCM |
   | `0x4060` | Reset injector pilot correction learning | PCM |
   | `0x4063` | Reset Oil Market Counter | PCM |
   | `0x4064` | Reset water in fuel level | PCM |
   | `0x40BA` | Clear Particulate values | PCM |
   | `0x900F` | Reset AC compressor protection counter | HVAC |
   | `0xDC02` | Oil change reset | AWDCM, TCCM |
   | `0xF002` | Clear Adaptations | TCM |
   | `0xF003` | Clear Oil Degradation | TCM |
   | `0xF011` | Clear Pre-Adaptations | TCM |
   | `0xF026` | Reset of battery monitoring data | BCM |

   Twenty-four identifiers; with `0x0202` the closed set holds twenty-five.
   Left out on purpose, each for a reason the name gives: the "…
   Exchanged" and "Component Replacement" declarations (they tell the
   module a part is new — a different statement from a reset, to be
   reviewed on their own); `Reset/ Clear Specified Function` (`0x040E`),
   `Activate service function - various` (`0x405B`), `Calibration
   Selection`, `Classification`, `Store adaptive parameters`, every "Set
   …" (they take a choice the data does not describe); `Clear SASM
   Calibration` (`0x200F`) and every "Clear … Calibration" (the car then
   needs the calibration this product does not run); `Clear EEPROM`,
   `Clean Data Flash`, `Erase Central Configuration`, the BCM's
   `Clear …_ARRAY` routines and `Reset Lock Timer` (meaning unknown);
   `Clear Power Module Parameter Set` under `0x201A` (unknown). Each may
   join by a later filling of the table, one line of this ADR per entry.
   The service-interval reset, named in the stage's own scope line, is
   in: `0x4024`.

3. **How a reset is run: opened, asked, answered, left.** The data gives
   these routines no time and no screen, so the run is the start and its
   answer. The extended session is opened first (`0x10 03`) for every run
   of this slice, the six declarations that say `01` included — the
   extended session is not less than the default one, and one mechanism is
   one less thing to get wrong on the first car; `0x31 01 xx xx` starts the
   routine with no option record, the data naming none; a `ResponsePending`
   (`0x78`) is waited through as the executor already waits for every
   service, five seconds more after each pending answer; **the start's
   positive answer is the result**, its bytes shown as bytes and said to be
   undescribed. Then one `0x31 03 xx xx` asks for results, because some
   modules keep them there: its refusal by name (`requestSequenceError`,
   `subFunctionNotSupported`) is recorded and ends nothing. No keep-alive
   loop and no stop: nothing is running after the answer. The way back is
   `0x10 01` on every ending, as decision 4 says. Once the run has ended the module's codes are read again, as
   after the self test and the clear, and both reads travel with the
   record. A refusal at the start ran nothing and reads nothing.

4. **The confirmation.** One question per routine, naming the module and
   the routine by the data's name, carrying the class `SERVICE_ROUTINE`,
   the low-battery line where there is one, and **one plain sentence for
   what a reset does**, in the interface language, by the kind the name
   gives: a learned value — "the module forgets what it has learned and
   learns it again as the car is driven; until then it may behave
   differently"; a counter — "the counter starts again, as after the
   service it counts"; a record — "the record is erased and cannot be read
   back". The control names the operation — "Run {name} on {module}" —
   and never holds the focus by default. Inside the service mode only. No
   wording about our own mechanics: the tester is an ordinary user (the
   owner, 2026-11-28).

5. **The record.** `routine_runs` as decision 10 defines it, with the
   routine's identifier and the data's name, the kind, `no screen` in
   place of the time and timeout, the session, every exchange in order
   with its answer by name, the result bytes, how it ended.
   `report-intake` accepts it and takes nothing from it as evidence. The
   readable report's "Service operations" lists it under the name.

6. **The guard, loosened for exactly this table.** `STAGE_2_ROUTINES` in
   `uds-execution` becomes the table above — identifier and the names it
   covers — and the guard checks the count of its entries against this
   ADR (twenty-five) and that the closed routine type is built from a
   table entry alone, never from a number; the shell's `RoutineRunService`
   may look an index record up in the table and may not build the type
   any other way. The one constructor `routine_control(sub_function,
   routine)` stays the one; the intent `RoutineControl` stays the one; the
   keep-alive stays the executor's; `SecurityAccess`, `RequestDownload`,
   `TransferData`, `InputOutputControl` and `EcuReset` stay forbidden
   everywhere. The rule "the routines this product sends are a closed set"
   is unchanged in kind: the set is longer and every member is named here.

7. **The bench.** `SYNTHMOD` declares `0x0406 Reset All Adaptions` in the
   synthetic index; the bench answers the start in the extended session
   with one status byte, refuses it in the default session, refuses the
   request for results with `requestSequenceError`, and the whole-stack
   test runs it end to end, finds the record with the name and the kind,
   and finds the two reads of codes. The run-time guard's list of services
   seen on the bus gains nothing: `0x10`, `0x31`, `0x3E` were there.

8. **Not in this slice.** Every identifier and name outside the table;
   routines with an option record; routines with a screen other than the
   self test; two routines in one go; a meaning for the status bytes;
   K-line modules (no routine declared). Steps 3 and 4 remain the outline
   of decision 10. Whether the "… Exchanged" declarations join is a
   question for a later line of the table, put to the owner with the first
   car's result.

9. **Version and gates.** `1.2.11` on the owner's word, once the slice is
   on the bench end to end. The row of `SAFETY_BOUNDARIES.md` for
   `routine_runs` and the guard's count change in the commit that adds the
   code, as every operation of stage 2 has. Validation: `IMPLEMENTED` /
   `FIXTURE_TESTED` on the bench; no bare-adapter gate exists for a write;
   `VEHICLE_CONFIRMED` is a tester's session in which a listed reset was
   started and answered — the L322 tester's TCM `0x4013` is the one asked
   for, and his session file will say what the module did.

### What this amendment does not decide

The actuators of step 3 and the adaptations of step 4; the "… Exchanged"
declarations; a meaning for any status byte; whether a reset the module
refuses should be tried again in another session (it is not: the refusal
is the record).

## Amendment, 2026-12-03: step 1 confirmed on a car

The first write of this product on a vehicle. The first tester, on build
1.2.14, car standing, ignition on, engine off, cleared the fault codes of
the instrument cluster of his Discovery 4 MY10 (L319, V8NA) through the
service mode, exactly as decisions 2, 3, 5 and 9 lay it out: the mode
switched on with its one acknowledgement, the module's codes read first
(two, both confirmed: B1A85-96, U0121-00), the clear confirmed once,
`14 FF FF FF` sent in the default session and answered `54`, the module
read again by the application and found empty, the whole of it in one
`dtc_clears` record. His Autel, run before and after as an independent
witness, listed the same two codes and then none.

**Validation: `VEHICLE_CONFIRMED`** — for step 1 over UDS `0x14` on that
module of that car, over `hs-can`. The DS2 `0x05` and KWP2000 `0x14`
clears of decision 9 remain `IMPLEMENTED` and untried on a car; the
extended-session retry of the amendment of 2026-09-18 was not needed (the
IPC accepted the clear in the default session) and remains
`FIXTURE_TESTED`. Step 2 stays as its amendment of 2026-11-28 left it,
`FIXTURE_TESTED`, the first car still ahead.

What this amendment does not decide: anything about steps 3 and 4; the
wake of a module through another (`VIM_CONNECT_01`), which is a decision
of its own once the data says what the method sends.

## Amendment, 2026-12-05: the shell steps a routine run by itself

Decision 10 had the interface ask for every step of a run. The keep-alive
and the way back to the default session therefore waited on a timer in the
window. Since this amendment the start command hands a running run to a
thread of the shell (`run_driver.rs`), which takes the same step at the
same pace until the run has ended; `routine_run_step` is no longer a
command, and the interface reads `get_routine_run_state`. The service
mode's consent, the confirmation per operation, the three prepared steps,
the record and the stop are unchanged.

**Validation: `FIXTURE_TESTED`** — the driver by its tests, the wiring by
two self tests on the bench in the built application, the window
minimised and nothing asked of it until the end (`CURRENT_STATE.md`,
2026-12-05). No adapter, no car.

## Amendment, 2026-12-15: what was refused is on the record

The first tester's file of 2026-12-10 held no self test and could not say
whether one had been tried: the service mode left no trace in it, and a start
refused before anything was sent was shown and forgotten. The session bundle
now carries `service_mode` and `service_events`: the mode switched on and
off, and every routine start and every clear refused before anything was
sent, with the module, the operation and the reason. Neither makes a report
of a session in which nothing was read. Nothing about what is offered, asked
or sent changes. `FIXTURE_TESTED`.

## Amendment, 2026-12-15: a number with a second name is not run

Decision 11 runs a declaration whose number and name are both in the table.
Where two documents of one car gave one number two names, the list kept the
first and dropped the other without comparing them. SDD does that with one
number of the table, `0x4026`. On the X250 of MY12 and MY13 `MDX_PCM_D_I4`
calls it "Reset DPF pressure sensor adaptation value", which is in the table,
and the general `MDX_PCM_D` calls it "Component Replacement", which decision
11 left out by name. Both documents serve every diesel of the year (until
2026-12-09 every engine), so every build since 1.2.11 offered the reset on
the V6, where the number is the other command by SDD's own word: on the MY10,
whose only diesel is the V6, it is "Component Replacement" and nothing else.
On the X260 of MY16 and the X761 of MY17 the second name is "Quality
monitor".

**The rule.** A reset is run only where every declaration of its number that
may apply to the car gives it a name the table covers. Otherwise the number
is listed with its other names beside it and not run, and the run guard
refuses it and says the name. Two names of the table are one meaning; a
declaration of an engine the car's description does not settle counts,
because it may be this car's.

**What it closes.** In the library of the day, `0x4026` on those four
programme-years and no other reset of any car. The I4 diesel of the X250
loses it with the V6, though the name is its own document's.

**What it does not decide.** Which of the two names is right on which engine:
the split of the engine controller's resets by the engine a document's name
states was put off by the owner the same day. And the index reader writes one
record per number and document: where one document gives a number two names it
keeps the last. SDD's documents do so 21 times, ten of them with `0x4026`; the
name kept there is the one outside the table, so nothing runs it, but the
rule does not see the pair.

**Validation: `FIXTURE_TESTED`** - by the list's tests, the run guard's and
the panel's, and by the application core over the owner's library. No car.

## Amendment, 2026-12-17: the modules behind a gateway are read

Most cars SDD serves keep their multimedia modules on a ring behind one
gateway - the touch screen, or the infotainment module before it - that
passes a diagnostic request on only after a routine command. `ADR-0039` and
the outline in decision 10 left them out because SDD's data names the
mechanism and not the routine. The owner asked for them after the first
tester's F-Type had answered with everything but its six multimedia modules
(«можливо в 1.2.21 спробувати вже опитати мультимедійну шину?», then «Так,
додаємо»).

**The evidence** is SDD's own way to these modules. The gateway mode is
routine `0x0300`, entered by the start and left by the stop, and the start
carries the module's address in two bytes. SDD opens the extended session on
the gateway first, sends the module's requests on the gateway's own channel
while the mode is on, stops it, returns to the default session and leaves the
gateway alone for two seconds; its network test does this for every module of
such a sub-network on every car that has one. The modules' addresses are in
the platform documents and have been in every issued library
(`sdd_physical_address`). No capture from a car stands behind it yet.

**The operation.** `SUB_NETWORK_READ`, class `SERVICE_ROUTINE`, in the
service mode, after one confirmation that lists the modules. For each module,
on one open route to its gateway:

1. the part number asked of the gateway itself, `0x22`;
2. `0x10 03`;
3. `0x31 01 03 00` and the module's address;
4. the same part number asked again, and `0x19 02 AF`: the ordinary reads,
   answered by the module with the gateway's identifiers;
5. `0x31 02 03 00`, `0x10 01`, and two seconds of rest.

1. **The gateway is brought back.** The whole is one call under the adapter's
   lock, and a stop of the run takes effect between two modules. The stop and
   the default session follow every start, whatever was answered to it. The
   gateway is told as left only by its own word to either of the two; without
   it the run waits six seconds, in which its session ends by itself, and not
   two.
2. **Nothing is started over a gateway that is still passing on.** What it
   calls itself is known from the first module of the run. Where another
   number comes in its place, it is told to stop, the module is not asked,
   and the run ends there.
3. **What answered is told apart.** An answer from behind a gateway carries
   the gateway's identifiers, so a gateway that answered for itself would
   look like its module. Where the two part numbers are the same nothing is
   told of the module. Where one of them is missing the codes are shown with
   that said, on the map, in the list of codes and in the module's own card,
   and a refusal is not told as the module's: a gateway may refuse for a
   module that is not there.
4. **An answer is its question's only when it repeats it.** The route stays
   open over several questions and the ring is slow. A whole answer that came
   too late is kept in the record as late; one that broke off is told as that
   and not as silence.
5. **The run ends with what it was begun for.** A link to the adapter lost on
   the way ends it, and the cable is taken up again by itself (`ADR-0043`,
   decision 17) only before its first module: by the second it may be in
   another car, and this is a command and not a question. So do the service
   mode switched off, another survey and a new session. While it runs no
   clear and no routine starts, and it does not start beside a routine.
6. **Nothing chosen on the screen.** The person chooses the sub-network of the
   surveyed car. The routine is one constant; the gateway and the address
   come from the loaded data through one closed type, and only where the data
   writes `ROUTINE_CONTROL`. `uds` gains one constructor, a routine started
   for one node; the guard names it, the constant, the stop, the type and its
   one way to be built, and what the interface may say.
7. **No evidence about addresses.** The record is a field of its own,
   `sub_network_reads`, with every exchange. It does not join `module_reads`,
   which the intake reads as a module answering at its own identifiers. That
   a run was begun is on the record before anything is sent.
8. **The gateway's own word on the ring.** Where the data lists them, the
   identifiers in which a gateway names the modules behind it (`0x4108`,
   `0x8334`) are read first, as ordinary reads. They are in the file and not
   on the screen: no car has shown yet what they hold.

**What it does not decide.** Clearing the codes of these modules, their live
values, their passports. The sub-networks on NGI, and the 29-bit layout of
the older L319, L320 and L322 (`ADR-0039`, decision 3).

**Validation: `FIXTURE_TESTED`** - the requests, the sequence and its ways
back by their tests, with answers that are late, broken off or missing, a
gateway that does not let go and a cable that dies; the whole of it on the
bench against a made-up car with a ring. Points 1, 2, 4 and 5 are as an
independent reading of the first draft left them, the same day. No car. The
first is asked of the first tester's F-Type.

## Amendment, 2026-12-19: a routine is run as SDD runs it

On the owner's word of 2026-12-18 and 2026-12-19: what SDD itself does comes
before any assumption of ours, and the differences found are to be mended.

**What was wrong here.** The amendment of 2026-11-28 said of the routines: no
security level on any, no run time on any, none takes a parameter. That is
true of the module indexes it had read and false of SDD. A second document of
each programme-year says how SDD runs each routine, and it names all three:
the session, the time, one or more bytes after the number, whether the
module's security is opened first, whether the results are asked for and how
they are judged. 8,607 procedures over 50 documents; 3,621 of them open the
module's security. Set against them, of the resets this product offered over
the fleet about a third were run as SDD runs them; the rest were run in
another session, without a byte SDD sends, or without the security SDD opens
first, and would have been refused.

**What is recorded.** `sdd-ingest` reads those documents
(`routine_profile.rs`, namespace `sdd_module_routine_run`), each paired with
its programme-year by SDD's own list of documents per car, and takes the
engines from the configuration menu, or from the engine controller's document
where the menu names none. A procedure behind the module's security is
recorded as that and no more: neither the level nor the bytes of it enter the
library. Decision 7 stands - this product opens no module's security.

**The rule.**

1. **A reset is run where SDD's data runs it and only as it does**: in the
   session named, with the byte named, for the time named. It is listed with
   the reason otherwise: behind the module's security; no procedure in the
   data; several procedures that differ in what they send and nothing in the
   car's description to tell them apart; an engine not stated. A copy of the
   library issued before this day holds no procedure at all, and that is said of
   the copy and not of SDD.
2. **The byte is the table's to allow.** Each line of the reviewed table says
   what may follow its number - nothing, or one byte - because SDD tells the
   functions of one number apart by it: `0x0406` with `0x00` is every
   adaption, with another byte one part of them; `0x4026` is the pressure
   sensor's with `0x0B` and another part's with another. A byte outside the
   line is another function and builds no request. Nothing longer than one
   byte, and nothing SDD computes as it goes, can be sent.
3. **`0x4063` leaves the table.** What SDD sends under it sets the market the
   oil service is counted for: a choice, not a reset. Twenty-three resets and
   the self test stay.
4. **The self test is run as its procedure says**, and where SDD has no
   procedure of its own for the module, as the module's index and the test's
   screen say: the extended session, the screen's time, no results asked for.
5. **A run ends as SDD ends it.** Where SDD asks for results, they are asked
   for from two seconds after the start until the module has them or the
   longest time the data gives has passed; a module that says it is busy, or
   says nothing, is asked again. Their first byte is read as SDD reads it and
   the interface says it in words: passed, failed, broken off. Where SDD asks
   for none, the answer to the start is all there is and the run is over when
   its time is. A module that gives no results of a routine it accepted has
   refused a question, not the routine: the run is complete and says so. Until
   now every self test was asked for results, and the tests that keep none -
   most of them - would have been shown as refused.
6. **The session.** A routine SDD runs in the default session is run there:
   `0x10 01`, then the start, and nothing is held. In the extended one the
   keep-alives hold it between steps; one the module does not answer is
   counted and ends nothing, because a module may be busy with its own test.
   The way back, `0x10 01`, is a step of its own after the run, whatever ended
   it - a start refused included, which until now was left without it.
7. **Two procedures of one command in two sessions** are one command: SDD
   offers both on one car, and the module's index allows every routine in the
   extended session, so that one is used.
8. **A second name of the number** (the amendment of 2026-12-15) withholds a
   reset only where its run carries no byte. Where it carries one, the byte
   says which function is meant and the other name is another function; and
   where SDD's data closes the reset by itself, that is the reason given.

**What it comes to**, over the 45 programme-years of 2004 and later on the
library exported the same day. With no engine stated 145 resets run, 111 are
behind the module's security, 36 have no procedure, 6 have several ways, and
199 of the engine controller's wait for the engine; of the self tests of the
car's own year (`ADR-0032`, amended the same day) 730 run, 62 are behind the
security and 47 wait for the engine. With an engine stated, over the 168 cars
the engines make of them, about half of the resets run - 825 of 1,664 - and
3,159 of 3,416 self tests.

The tester's gearbox reset of the amendment of 2026-11-28, `0x4013`
on the L322 of MY10, is run as before: the extended session and no byte.

**The guard** counts the lines of the table and the options each must carry,
names the third routine constructor, `routine_start_with_option(routine,
option)`, and the one place that may call it, and checks that the closed type
refuses a byte its line does not cover.

**Why not all of them.** Of the 839 resets that do not run with the engine
stated, 678 are behind the module's security, and so are the 257 self tests.
The other 161:

- 82 SDD offers on no car at all, though the modules' indexes declare them: the
  flight recorder of the `RDCM`, the adaptions and the oil counter of the
  `AWDCM`.
- 21 are a second number of one thing: the gearbox's `0x0413`, on cars where SDD
  clears the adaptions with `0x4013`, and this product with it.
- 24 SDD offers on that car with another engine only.
- 2 are a fault of ours: the hybrids of the L405 and the L494 of 2016, whose
  condition in the menu the reader does not know yet.
- 32 are the seats' of the X351 of 2013 and the X260 of 2016. SDD takes one of
  two commands by the model year; this product is told the programme-year and
  not always the year.

**What it does not decide.** The routines behind the module's security; the
choice by the model year; whether the module's index and a procedure that
disagree on the session are to be reconciled - the procedure wins. And SDD also
resets by programs of its own, beside the documents read here. The gearbox's
adaptions of the L319, L320 and L322 of before 2010 it clears with the same
`0x4013`, in the default session and with no security: this product does not
offer it there yet, and can. The engine's adaptions of those cars and of the
X150, the suspension's of the L405 and L494 and the petrol engines' flight
recorder are behind the security; the headlamps' of the X150 are not, and are
not read to the end. None of these is in the numbers above.

**Validation: `IMPLEMENTED` / `FIXTURE_TESTED`** - the reader, the choice and
the closed type by their tests, the run on the bench from end to end: a test
that is busy when first asked, a module that is silent, a reset with its byte.
No car yet.

## Amendment, 2026-12-19, the second: a reset is offered where SDD's menu offers it

On the owner's word of the same day, after an inspection of the day's work:
every point of it in turn, and the three faults it found in the offer of a
routine mended as one change - the conditions of SDD's menus, whether SDD
offers a procedure at all, and what an older copy of the library does.

**What was wrong.** The first amendment of this day ran a reset wherever SDD's
data holds a procedure for it. A procedure in the data is not an item on a
car's screen. SDD's menu of the programme-year says which procedures are run on
which car, by conditions on the car: its engine and the engine's capacity, what
its configuration says, what SDD's own list of cars states of the variant. Of
those conditions the reader took one - the engine an item itself names - and
took it as it stood, a condition the menu turns round included. And the
procedure of a module with no item at all was run like any other. Counted on
the 55 programme-years of the library, every engine of each stated in turn, of
the 829 resets build 1.2.22 runs (825 on the 45 programme-years of the first
amendment, and four of the X-Type's):

- 133 no item of the car's menu runs, or the items that do ask for another
  engine. The battery monitor's reset is 63 of them, on sixteen programme-years:
  the module's index declares it and the data holds its procedure, and SDD's
  item for a replaced battery runs another routine there, `0x040E` of the
  gateway, for which the reviewed table has no line.
- 299 SDD offers under a condition the car's configuration settles - memory
  seats, a rear seat module, the gearbox, a particulate filter. This product
  offered them on every car.
- 22 hang on the capacity of the engine, which the description may state and
  the reader did not ask for.
- 12 the menu runs only in a way that opens the module's security: the open
  way that was run is one no item uses.

**The rule, continued.**

9. **A reset is run where an item of SDD's menu for the car runs its
   procedure, and nowhere else.** An item is on a car's menu where every
   condition of it holds together with those of every heading above it; a
   condition may be turned round, and then holds for every value but the one
   named; values are compared without regard to the case they are written
   in; an item or a heading may stand several times, each under conditions
   of its own, and one that holds is enough. The library says of every
   procedure whether a menu runs it and under what, both ways: `offered=yes`
   with the conditions, or `offered=no`, and with either the mark that the
   menu's conditions were read (`conditions=read`). A reset whose procedure
   no item runs on this car is listed with that reason, `NOT_OFFERED`.
10. **What is known of the car** when a condition is asked: the programme,
    the year, the engine and its capacity, from the vehicle's description;
    what SDD's own list of cars states of the variant the description names -
    the powertrain of a hybrid, the fuel, the supercharger; and, once the
    car's configuration has been read in the session, what the configuration
    sets. A condition then holds, fails, or is open.
11. **A way whose condition fails is not this car's.** Of the ways left,
    where all send the same and one holds for certain, the reset runs. Where
    none holds for certain, or they send different bytes, it waits for what
    would settle it and says which: the engine or its variant
    (`ENGINE_NOT_STATED`); the configuration, where the car's configuration
    can say and has not been read (`CONFIGURATION_NOT_READ`). When a read of
    the configuration ends, the resets are worked out anew with it, the
    session prepares a run from that, and the screen follows; the read is not
    said to be over until that is done, because the screen stops asking at
    the word. On a car whose
    configuration this product does not read - SDD keeps it in pages there,
    `ADR-0028` - the reason is that one (`CONFIGURATION_NOT_READABLE`):
    "read it first" is not advice that can be followed. A condition neither
    the description nor the configuration can say does not hold a reset back
    where the bytes are the same: SDD itself asks the person at the car then,
    and it is that person who asked for the reset.
12. **The self test is not the menu's.** SDD runs the self test of a module
    from its list of the car's modules, and no item has to name it. The
    conditions only choose between two ways where there are two.
13. **A copy of the library says of itself what it does not hold.** A copy
    issued before the run procedures came runs no self test by the index and
    the screen any more - that is SDD's way for some modules and not for
    others - and says that the copy is older. The copies made for build
    1.2.22 hold the procedures, and say of one that an item names it without
    saying under which conditions: a record is taken for an offer, or for
    none, only where it carries the mark that the conditions were read. So
    such a copy says of every reset that the copy is older, and runs the self
    tests. In neither case is the reason given as SDD's: `NOT_OFFERED` is
    said only of a procedure a marked record gives as `offered=no`.
14. **Which engines a document of routines serves.** The engines SDD names as
    of that fuel, as before, and the engine of every variant of SDD's list of
    cars to which the menu offers one of the document's routines by what the
    list states of that variant alone. So the hybrid of the L405 and the L494
    has the diesel controller's routines: the menu asks for it by its
    powertrain, not by a name. A condition the list does not state - a
    filter, a market - is not taken for granted there: read the other way, a
    petrol engine of the diesel's capacity had three of the diesel's routines.
15. **The menus of the older Jaguars.** SDD keeps the menus of ten older
    programmes apart from the cars' own documents; five of those programmes
    have run procedures, and their menus are read from there. Read beside the
    cars only, the X-Type's two gearbox resets had no item and would have been
    withheld as SDD's own choice. A programme-year with run procedures and no
    menu now stops the export of the library and names the car: "offered
    nowhere" is not a default to fall into.

**What it comes to**, on the 55 programme-years, every engine of each stated
in turn, the capacity not stated and no configuration read: of 1,662 resets
370 run; 195 wait for the configuration to be read; 137 wait for a
configuration this product does not read; 22 wait for the engine's variant;
133 are not on SDD's menu; 682 are behind the module's security; 123 have no
procedure. Were every configuration read and every condition met, 692 would
run and the 32 of the seats would be told apart by it. With no engine stated:
66 run, 64 wait for the configuration, 199 for the engine, 25 are not on the
menu, 111 are behind security, 36 have no procedure. The self tests are as
they were: 3,215 of 3,472 run, 257 are behind security. Of the faults the
first amendment named as ours: the two hybrids of 2016 run their two resets,
and the 32 of the seats are settled by the configuration where it is read.

The numbers are not written by hand. A script counts them from SDD's menus and
from the answers of this product's own core, and writes them into
`CAPABILITY_MATRIX.md`, with what the menus run that the reviewed table has no
line for: 164 routine numbers on 287 pairs of module and number.

**The guard** is as it was: no operation is added, none is sent that was not
sent before, and the closed table is untouched. The change takes resets away.

**What it does not decide.**

- ~~Reading the configuration SDD keeps in pages - seventeen programme-years,
  most of those from 2014 on. Until it is read, the 137 resets above stay
  without a way to settle them, and so do the optional modules of those cars
  (`ADR-0046`).~~ Read since the same day (`ADR-0028`, amended).
- What SDD runs from programs of its own and not from an item's procedure.
  The library does not hold it, and a reset SDD reaches only that way is
  listed as not on the menu. The gearbox's adaptions of the L319, L320 and
  L322 of before 2010 are one: SDD clears them with `0x4013`, and the
  gearbox's index of those cars does not declare that routine, so running it
  would be the first operation sent to a module that does not declare it. It
  is the owner's separate decision and is not built.
- The values SDD derives from the VIN alone.

**Validation: `IMPLEMENTED` / `FIXTURE_TESTED`** - the menu's rule, the
conditions, the three states of the offer and the copies by their tests on
invented data; the bench from end to end for a reset that waits for the
configuration and follows it once read, in a test and in the built
application, where the walk found two faults the tests had not (the journal
of this day). The first tester's two cars, their own configurations replayed
through the core: on the Discovery 4 the seat's and the gearbox's resets run
once the configuration is read; on the F-Type the seats' and the gearbox's
run at once, and the disc wear's once it is read. A replay is not a car, and
no car has answered any of it.

## Amendment, 2026-12-19, the third: a reset is run as an item of its own, with the steps SDD has around it

On the owner's word of the same day, as the first build of the line of stages
he accepted (`ROADMAP.md`): the resets of 1.2.23 read against SDD's menus once
more, item by item, and three faults mended.

**What was wrong.** The second amendment asked whether an item of SDD's menu
runs the reset on this car. It did not ask what else that item does.

- A reset in SDD is a list of steps and the routine is one of them. The screen
  that says when the reset is needed stands before it; so do the ignition
  switched on and, for a gearbox, the selector put in Park; after it the
  ignition goes off and the codes of that module are cleared. This product
  sent the routine and said nothing of the rest.
- Some resets SDD runs only as a step of something larger. The seat's,
  `0x0406`, is always followed by the seat's calibration; `0x0402` of the two
  seat-belt pretensioners stands in the middle of the procedure for a newly
  fitted one, for the case that it was set up for the other side. 1.2.23
  offered the seat's alone on 84 of its 370 rows, and the pretensioners'
  wherever the configuration would say the car has them.
- "SDD's own menu does not offer this" was said of the engine's service reset
  on 17 rows of the newer cars. SDD does offer it there, by a program of its
  own that runs the same routine behind the module's security.

**The rule, continued.**

16. **A reset is run where an item of SDD's menu for the car runs its
    procedure and does nothing else to the car.** Beside the routine such an
    item has only screens, the ignition and the gear, the check of the
    voltage, and the clearing or the reading of codes. An item with anything
    more is a larger procedure. Where the car's items are all of that kind the
    reset is listed with that reason, `PART_OF_PROCEDURE`, and waits for the
    whole procedure. The library says of every procedure whether it has an
    item of its own and under which conditions (`own`, `own_when`); the
    conditions are weighed as decisions 10 and 11 have it, by the reset's own
    item and no other.
17. **What SDD has done around a reset is said before it and after it.** The
    library keeps the steps of the way on which every question is answered yes
    and every step succeeds, in SDD's order and one word each (`before`,
    `after`). The question before the reset lists them; when the reset is done
    the screen lists those that are left. The person does them: the product
    does not switch an ignition, does not see that it was switched, and does
    not say that it was. The clearing of the codes stays the operation of step
    1, with its own button and its own question, and is not folded into the
    reset. Where the step before it put the ignition off, "switch it on again"
    is said with it, because SDD's own clearing does that by itself.
18. **When the reset is needed is said too**, where SDD has a screen that says
    it: after the oil was changed; only when the filter was replaced, because
    the old one can overfill and be damaged; after the short circuit was
    found. The library keeps the screen's name, and the product has a closed
    list of the occasions with words of its own in three languages.
19. **A step this product has no sentence for is not left out in silence.**
    The reset that asks for it is not run.
20. **SDD's service reset of the newer cars**, a program of its own, runs the
    module's procedure by the service every item uses. An item that starts it
    is an item of those procedures, and the reset there says what is true:
    SDD opens the module's security first.
21. **Every copy of the library made before this says nothing of it**, and its
    resets are not run: the reason given is the age of the copy. The copies
    made for 1.2.23 were not sent to anyone.

**What it comes to**, on the 55 programme-years, every engine of each stated
in turn, the capacity not stated and no configuration read: of 1,662 resets
266 run; 57 wait for the configuration to be read; 19 wait for the
engine's variant; 380 SDD runs only as a step of a larger procedure; 116 are
not on its menu; 701 are behind the module's security; 123 have no
procedure. The self tests are as they were. No configuration is out of reach
any more (`ADR-0028`, amended the same day), and the reason that said so,
`CONFIGURATION_NOT_READABLE`, is gone. Fewer resets run than in 1.2.23: those
that went are the ones SDD does not do by themselves.

The reading of the items was checked against a separate one, written apart
from this product: 199 of the profiles' procedures for a reset of the table
have an item of their own, the same 199 by both, with the same steps and the
same screens.

**The guard** is as it was: no operation is added, none is sent that was not
sent before, and the closed table is untouched.

**What it does not decide.**

- Running SDD's larger procedures whole - the seat with its calibration, the
  gearbox with its drive. That is a stage of its own: first shown step by
  step, and run once a routine has answered on a car.
- The routine the battery's item runs on the newer cars, `0x040E` of the
  gateway, and the gearbox reset of the L319, L320 and L322 of before 2010.

**Validation: `IMPLEMENTED` / `FIXTURE_TESTED`** - the reading of an item, the
rule, the sentences and the question by their tests on invented data; the
resets of the library counted through this product's own core.

## Amendment, 2026-12-20: the gateway's own list of its network is used

Decision 8 of the amendment of 2026-12-17 had the gateway's list read and kept
in the file, and nothing said of it, because no car had shown what it holds. An
X152 of MY14 has. Asked for `0x4108`, which SDD names the snapshot of the
sub-network, address after address, its FCDIM answered `6E 80 86` and zeros. The
modules at `0x80` and `0x86` then answered through it, each with its own part
number. For the other four it refused the routine with `7F 31 22`, and the car's
configuration says of three of them that they are not fitted.

1. **What the list does not name is not asked.** It is recorded as not listed,
   with no exchange. A list that names none of the car's modules decides
   nothing, for the ring may be asleep, and all of them are asked as before; so
   are they where the data has no such record or the gateway does not answer it.
2. **What is said of such a module** is that the gateway does not see it, with
   the configuration's word beside it: not fitted; fitted, and then without power
   or not working; or neither, where the configuration does not decide.
3. **A refusal is said in words**, here and wherever a module refuses, with the
   standard's number beside them. The standard's name stays in the file.

Nothing is sent that was not sent before, the closed types are as they were, and
the guard is untouched.

The reading behind a gateway is `VEHICLE_CONFIRMED` on that car. The use of the
list is `FIXTURE_TESTED`, on what the car answered; the bench's gateway now
lists and refuses as the car's did.

## Amendment, 2026-12-22: a clear and a routine go to the car that was read

Status: accepted on the owner's word («Так, по черзі», 2026-12-22), the first of the
steps he took from an outside review of the code that day, each claim of which was
read again in the code before it was put to him (journal, 2026-12-22).

What the review found, and the code showed:

- **A refusal was taken for a read.** A module that answered the read of its codes
  with a refusal left a read that counted as done: the clear was offered for it,
  went out, and its record said that nothing was erased. A refusal of the read
  after a clear was taken for "no codes left".
- **A read counted for the whole session.** Codes read of one car stood as the
  ground of a clear after the cable had been put to another car in the same
  session, and of ProwlOne DX's clear while the cable was in no car.
- **A clear could cut across a routine**, and a new session left a routine's module
  in it with nobody to end it.

Decided:

1. **Only a read that brought the codes counts** as the read decision 9 asks for;
   a refusal leaves the read before it standing, or none. After a clear or a self
   test the module's codes are what a read that brought them says, and are
   unknown where the read after it was refused or silent.
2. **A read counts on the link to the car it was made on.** The link ends with a
   connect, a disconnect, a lost cable, the bench, and a connector with no car's
   battery on it (`ADR-0030`, amended the same day). After it the codes are read
   again before a clear, and what a self test is set against is only what was read
   on its link.
3. **A clear and a routine never overlap.** No clear while a routine runs, no
   routine while a clear is under way, and a new session stops a routine still
   running, as the person's own stop does, before it drops what the session holds.
4. **The windows say the same.** ProwlOne offers the clear only after a read that
   brought the codes, shuts "New session" while anything runs, and the clear and
   the routines while the other runs. ProwlOne DX does nothing with a car - a
   clear, a routine, a read of its blocks, its live values - until the car that was
   read is at the other end of the cable again, known by its number; a car that
   gives none is checked again first. What was read stays to be looked at, with a
   plate that says why nothing can be done; a block not read again after a clear is
   said to be unknown, not clean.

Nothing new is sent to a car: what is sent is sent less often. The guard is
untouched; the row of `dtc_clears` in `SAFETY_BOUNDARIES.md` says what is read
first.

`IMPLEMENTED` / `FIXTURE_TESTED`: the core's tests of a refusal, of a read on
another link, of a connector with no battery, of a clear under a routine and of a
new session under one; the windows' tests of each.

## Amendment, 2026-12-22 (later): the configuration read of a car goes with its link

On the owner's choice of the three put to him («прив'язуємо конфігурацію до під'єднання
авто, як коди»), the last step of the day's outside review.

The second amendment of 2026-12-19 kept a configuration read of a car for every survey of
"that car" in the session, so that describing the same car again - choosing its engine -
works out SDD's resets with it and does not read it again. "That car" was known by its
programme alone: a second car of the same programme checked in the same session, without
"New session", was judged by the first car's options - which optional modules are fitted,
which resets SDD's menu offers - and its own configuration was not read.

The configuration now goes with the link to the car it was read on, as the codes do
(the first amendment of this day): described again on the same link it stays, and the
rule of 2026-12-19 holds for what it was made for; on another link - the cable taken out
of the car, by the 9 V rule, or connected anew - it is forgotten, the configuration read's
own state with it, and ProwlOne's next check reads the car in hand. Cost: one read of the
configuration after the cable has moved, 4.7 s on the tester's car. Limit: an adapter that
does not measure the connector's voltage cannot tell that the cable left the car; with it
only a new connection or "New session" parts two cars.

ProwlOne DX reads the configuration in every check and begins a session for every car
that names itself: nothing changes for it.

`IMPLEMENTED` / `FIXTURE_TESTED`: the core's test of a configuration on its link and on
another; the window's test of the configuration forgotten.

## Amendment, 2026-12-22 (night): one operation at a time, sent once, over the link it was confirmed on

On the owner's «Так, по черзі» and «Виправляй кожне зауваження системно», the first
group of a second outside review of the day (journal, 2026-12-22, night): its
findings 01 and 03, and a self test's codes after the link moved. The first amendment
of this day bound a clear to a read on the link, checked before the clear was
prepared; three ways round it were left, and each was reproduced by a test that
failed before this change.

1. **Over the link of the read the person confirmed it on.** A clear and a routine
   name the link of the read the window showed (`link` in the request; every read
   says its own). Nothing is sent where the cable is on another link, and the link
   is compared again under the lock the request is sent under: a link that moved
   between the gate and the send - a lost cable, a connect, a connector with no
   battery - sends nothing. Every later step of a routine and every module of the
   reading behind a gateway goes over the link its run began on, or not at all, and
   once the link has moved the run sends nothing more: no keep-alive, no request for
   results, no stop, no way back.
2. **Sent once.** A request that changes the car's state is never sent again over a
   link taken up under it. A channel that did not open is a request that was not
   sent; the cable is taken up again for what follows, and the link that comes back
   is another one, on which the person reads and confirms again (`ADR-0043`, amended
   the same night).
3. **One at a time.** A clear, a routine's start, the start of the reading behind a
   gateway and a new session go one at a time; a start that finds another under way
   is refused and kept apart from the record of the one under way. A step of a run
   under way is short and is waited for; a stop and a new session wait for whatever
   is under way, each bounded by the exchange's own limit. A new session stops a
   routine still running and ends the reading behind a gateway between two modules,
   both recorded in the session they were confirmed in; nothing of the session
   before lands in the new one.
4. **Not known is not "not done".** A clear, or a routine's start, that may have
   reached the module and was not answered is `UNKNOWN`, not `FAILED`: the module is
   read again over the same link, and its codes then are what it holds. A clear the
   module refused, or that was not sent, leaves its codes as they were in both
   windows.
5. **A routine's codes before it** are the fault-code read over its link, taken
   before the start. With none, no code after the run is called new. ProwlOne offers
   a routine only for a module read in this connection.

`IMPLEMENTED` / `FIXTURE_TESTED`: eighteen tests of the core on the bench - a link
that dies under the clear, a link moved before the clear's and the routine's send, a
read before the cable was put back, an unanswered clear and start, a run whose link
moved, a self test with and without a read before it, two clears at once, a clear and
a routine's start each held while the other is asked, a new session held against a
clear before and after its send, two starts of the gateway reading at once, the
gateway reading under a clear, and the next clear after a refusal; the interleavings
are forced at named points in a test, not timed. The windows' tests of the link they
name, of an unanswered clear and start, of a refused clear, and of a routine key that
waits for a read. Not on a car, and no real adapter has lost its link under a clear.

## Amendment, 2026-12-22 (night, later): a configuration read over two links settles nothing

The review's finding 06, the last of the night's on this decision. The configuration
went with its link (the amendment before), but a read that began on one link and went
on over another was settled by the link of its last step, and kept as the car's. Now a
read whose link moved under it reads nothing more, ends saying why, and settles nothing
of the car: neither the optional modules nor SDD's resets are worked out from it, and
the next check reads the car in hand. Described again on the same link, the
configuration stands, as the rule of 2026-12-19 wants.

`IMPLEMENTED` / `FIXTURE_TESTED`: the core's tests of a read on one link (settled), over
two (nothing settled, the reason said), and finished from the window after the link
moved; each seen to fail first.

## Amendment, 2026-12-25: "busy" to a command is its answer

A read whose module says "busy, repeat the request" is asked again from today
(`ADR-0043`, decision 18), the three reading steps behind a gateway among them. A
command is not: the clear, a routine's start and stop, the sessions and the gateway's
mode around them go out once, and "busy" is told as what the module said. The person
who confirmed it decides whether to do it again. A routine's question for its results
is asked again as before (2026-12-19).

`IMPLEMENTED` / `FIXTURE_TESTED`: a clear answered "busy" is on the wire once, on CAN
and on KWP2000. Not on a car.

## Amendment, 2026-12-25 (night): what a read is the ground for, and until when

On the owner's word, before ProwlOne DX goes to a tester («я закрив би ці три вади, по
одному невеликому виправленню на кожну»): the findings of the third outside review
(2026-12-23) that stood open after the tree went back to 2026-12-22. The first of the
three is the window's, in `ADR-0049` (amended the same night); these are the other two.

1. **A read ends in the session it was begun in.** A new session waits for a read of the
   car under way, as it waits for a clear (the amendment of 2026-12-22, night), and
   begins when that read is in the session before it. Until now such a read could end
   in the new session, and was its ground for a clear. The wait is one exchange at the
   most, with the limit that exchange has. A reading of the voltage is not waited for:
   it is the ground of nothing.
2. **The look after a clear or a routine is a look at the same car.** The read of the
   codes that follows either goes over the link the command went over, compared under
   the lock it is sent under, or is not made. Until now it went over whatever link was
   there by then, and the codes of another car would have stood as what this one was
   left with.
3. **A clear or a routine that reached the module, or may have, ends the read before
   it.** What the module holds may have changed, so that read is no ground for the next
   clear; the one after it is. Where that one could not be made, the codes are read
   again first, and both applications say so. A command the module refused, or that was
   not sent, leaves the read as it stood.

Nothing new is sent to a car. The guard's rule for the one place that asks a car for its
number knows the line by which a new session waits for it.

`IMPLEMENTED` / `FIXTURE_TESTED`: five tests of the core on the bench - a new session
begun under a read; the read after a clear whose link moved; a clear after one that was
not looked at, after one that was not answered, and after a self test that was not - and
one of ProwlOne DX's window; each seen to fail first. Not on a car. A cable that does not
measure the connector's voltage cannot tell that it was moved to another car, as before:
with it only a new connection or a new session parts two cars.
