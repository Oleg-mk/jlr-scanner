# ADR-0022: Live reading — the same read-only reads, repeated at a stated cadence

Status: accepted, 2026-09-10. Owner's decision in discussion; no code yet.
The owner names this the start of the 1.1 line.

## Context

Every read the product makes today is one shot, on a button press: a
`ReadDataByIdentifier` (`0x22`) for one identifier of one module, a
`ReadDTCInformation` (`0x19`), the J1979 calibration identification, or a
listen on one bus for a stated number of seconds. That is the right shape
for a survey and for a report, and the wrong shape for watching a value: a
tester who wants to see coolant temperature climb, or the four wheel speeds
side by side while ESP complains, has to press the button again and again.

The owner asked, on 2026-09-10, for visualisation — gauges, a car seen from
above with its wheels and doors lit, cards for fault codes — and listed six
blocks: engine and gearbox, fault codes, fuel and emissions, electrics and
battery, chassis and comfort, and the CAN bus itself. Before answering, the
exported library was read for what it actually holds. Of its 15,281
identifier-parameter definitions (4,977 distinct names), the blocks are
served like this, counted by parameter and by the module SDD scopes it to:

| what | parameters | where |
| --- | --- | --- |
| fuel trim | 1,207 | PCM |
| battery, voltage | 1,204 | PCM, TCM, HVAC |
| temperatures | 834 | PCM, HVAC, FCDIM |
| throttle | 253 | PCM |
| gear, transmission | 215 | TCM, PCM |
| steering angle | 217 | SASM, BCM |
| boost, manifold | 162 | PCM |
| doors, bonnet, tailgate | 131 | PDM, DDM, RDM |
| vehicle speed | 98 | BCM, TCM |
| engine speed | 86 | BCM, RDCM |
| wheel speeds | 55 | RDCM, AWDCM, TCCM |
| coolant temperature | 55 | — |
| tyre pressure | 13 | BCM |
| particulate filter | 12 | PCM |
| fuel level | 8 | PCM |
| airbags, restraints, seat belts | **0** | — |

Four of the six blocks are served, and served **per module** — which is the
capability a cheap OBD-II dongle lacks: it reaches the PCM at the standard
address and nothing else, while the library names the steering-angle
sensor module, the rear differential module, and four door modules
separately. Two blocks are not served: restraints, for which the catalogue
holds nothing, and the traction battery of an electric or hybrid car, which
the SDD era barely has.

Three facts bound what can be promised. First, **no read has yet been made
from a real vehicle**: every value the product has ever shown came from a
fixture, a replay or the bench. Second, **the cadence is unknown**: each
parameter is one request and one response over ISO-TP, through the
MongoosePro framing, and nobody has measured how many of those the adapter
carries in a second. A gauge that promises ten updates a second and delivers
one is worse than a table. Third, **SDD holds no signal map**: it says which
identifier to ask a module for and how to decode the answer, not how the
same value is laid out in the frames modules broadcast to each other. Values
can be asked for; they cannot be overheard.

Since 0.9.7 every shell command runs off the window's thread
(`CURRENT_STATE.md`, 2026-09-10), which is the precondition for anything
that runs for minutes while a person watches.

## Decision

1. **One new operation, `LIVE_READ`, of class `READ_ONLY`.** A live read is
   a loop of requests the product is already permitted to make — today
   `ReadDataByIdentifier` for identifiers the loaded library lists for a
   module, later SAE J1979 mode 01 (decision 7) — sent one after another to
   a chosen set of module-and-identifier pairs, at a stated cadence, until
   stopped. No new service enters the `uds` crate's request constructors.
   The loop runs in the default session: it never sends
   `DiagnosticSessionControl` (`0x10`), never sends `TesterPresent`
   (`0x3E`), never asks for security access. An identifier a module answers
   only in another session is unavailable to the live read, with that
   reason, exactly as `SAFETY_BOUNDARIES.md` requires: unknown fails closed.

2. **The live set is chosen from the library, never typed.** A set is a list
   of `ModuleReadRequest`-shaped entries — module family and identifier —
   each of which passes the same `prepare` step that validates a single
   read today, so the interface still cannot supply bytes, service numbers
   or addresses. A set holds at most sixteen entries; one request is in
   flight at a time; entries are visited in order, round after round.

3. **The cadence is stated, measured and shown — never assumed.** Two
   constants live in one place in the shell: the shortest gap between two
   consecutive requests, initially 100 ms, and the longest a live read may
   run without being started again, initially ten minutes. Before any gauge
   is drawn, the achieved rate is measured on the bench and then on the
   first hardware session, and recorded in `CURRENT_STATE.md`. The interface
   shows the round time it actually achieves beside the values, so a
   parameter that refreshes every two seconds is shown to refresh every two
   seconds.

4. **Stopping is always possible and always quick.** The loop takes the
   adapter for one request and releases it, never for its own lifetime —
   unlike a capture, which holds it for the whole listen — so a stop, a
   disconnect, or any other command gets through between two requests. The
   loop stops itself on an adapter error, on disconnect, and at the time
   cap. An entry that fails three rounds running — silence or a negative
   response — is dropped from the set with its reason; when the set is
   empty the loop stops. A live read never survives a new session.

5. **Every sample is evidence of exactly what one read is evidence of.** The
   session report gains a time series: for each sample, milliseconds since
   the run began, module, identifier, raw bytes, and the value decoded with
   the catalogue's converter and unit, carrying the same validation marks a
   single read carries. On the bench every sample is `SYNTHETIC`, and
   `report-intake` refuses the bundle as it refuses any bench bundle. A
   series from a car proves that the module answered at that address on
   that route, as a single read proves it, and says nothing more: no
   `VEHICLE_CONFIRMED` follows from a live read on its own, and the meaning
   of a value is the catalogue's decode, not ours.

6. **What is drawn is what the data holds.** Values with the catalogue's
   units and named states; the smallest and largest seen in the run; a
   trend over the run; and, for the modules SDD names, their place on the
   network map the product already draws — wheels, doors, steering as nodes
   that light up. A parameter without a converter is shown raw and labelled
   raw. Nothing is drawn for which the library holds nothing: no restraint
   status, no traction battery. A gauge is added only for a value whose
   achieved cadence (decision 3) makes a gauge honest.

7. **Standard J1979 live data is a separate slice.** `obd-j1979` gains mode
   01 (current data: engine speed, vehicle speed, coolant temperature,
   throttle, intake pressure, fuel trims, fuel level, MIL status and the
   fault-code count) and mode 02 (freeze frame), both read-only and
   standard-defined, so they are proven on the bench without a car and work
   on any car with an OBD-II port, not only a JLR. They complement the
   manufacturer identifiers of decision 1; they do not replace them, because
   the standard reaches one module and the library reaches every one.

8. **Where it lives.** The loop is an execution concern of the shell: a
   `LiveReadService` composes today's `ModuleReadService::prepare` and the
   adapter service per request; the set comes from knowledge — the loaded
   library's catalogue; the interface renders. `JLR KNOWLEDGE != PROTOCOL
   != TRANSPORT != UI` holds as it stands, `diagnostic-execution` still does
   not depend on `uds`, and no new crate is needed to begin. The bench
   answers `0x22` in a loop already and gains mode 01 with decision 7, so
   the shell's end-to-end test drives a live run on every commit.

9. **Order.** (a) This ADR. (b) The cadence measured on the bench. (c)
   `LiveReadService`, the recording, and a plain table of values — no
   gauges. (d) The visual layer of decision 6. (e) Mode 01 and 02. Steps
   (a), (b) and (e) need no car. Steps (c) and (d) are better begun with one
   real session report in hand, because they build over a read path that
   has never met a vehicle; the first tester report outranks them.

## What this does not decide

- **Overhearing values** from broadcast frames. SDD gives no signal map, and
  a map guessed from traffic would be an assumption recorded as a fact. If
  one is ever wanted it needs its own ADR and its own source of truth.
- **The traction battery** of an electric or hybrid car: out of the era the
  product serves; nothing in the library, nothing on screen.
- **Restraints and seat belts**: nothing in the library, nothing on screen,
  until the library says otherwise.
- **Bus error counters** (TEC, REC): those belong to the adapter, and
  whether the MongoosePro exposes them is unverified. Bus load computed
  from the product's own capture is a small matter and is not held back.
- **Use in a moving car.** Decided on 2026-09-17 as "a diagnostic
  instrument for a standing vehicle"; **reversed by the owner on
  2026-11-28** at a tester's question (the L322 tester, issue #1: a
  converter lock-up shudder at 22–25 km/h on a cold ZF 8HP70, climate
  regulation on the move, boost on a climb — faults that show only while
  driving): reading on the move is allowed when a passenger runs the
  application and the driver only drives. Nothing in the mechanism changes
  — the same cadence floor, the same one-request-at-a-time, the same
  ten-minute cap, every value with its time in the report. Both tester
  guides say so in the same change.

## Consequences

- A live read puts continuous request traffic on a diagnostic bus of a real
  car — at the initial floor, at most ten requests a second, which is what a
  scan tool does. The cap, the stop and the per-request lock of decision 4
  exist for that reason and are not optional.
- The session report grows with every run, bounded by the cadence and the
  time cap; the intake reads the series as it reads today's observations.
- The measured cadence decides the design of the visual layer. Nothing about
  gauges is settled until decision 3 has numbers.
- Whether any of this works on a car is learned the way everything else is:
  from a tester's report. The bench proves the software; a vehicle proves
  the vehicle.

## Measured, 2026-09-10

Decision 3 asked for numbers before a gauge; they are in
`docs/evidence/mongoose-link-cadence-2026-09-10.md`. The link to the
adapter answers a request in a median 15.6 ms; opening and closing a route
costs about 50 ms; the product's own read path costs 0.01 ms a read on the
real library. The cadence is therefore the link and the module, never the
software. Two things follow for the service of decision 8: it keeps the
route open for the run and closes it on stop, and the 100 ms floor of
decision 3 is the binding limit by choice — a courtesy to the bus, ten
requests a second, below what the link would carry. The module's own answer
time waits for a car.

## Built, 2026-09-10: the loop steps, and the route is not held

Decision 9(c) is in the product. Two things about the shape of it differ
from what the measurement above suggested, for reasons the code makes
unavoidable; they are recorded here rather than left as a surprise.

**The route is opened and closed per request, not held for the run.** The
device refuses a second open while one is open (`RouteAlreadyOpen`) and
refuses to close the transport with a route open (`ActiveRoute`). Decision
4 requires the loop to release the adapter between requests so a stop, a
disconnect or any other command gets through; a route left open across that
release would therefore fail every other command in the application, and a
disconnect with it. Decision 4 is a safety decision and wins. The cost is
the ~50 ms of open and close measured above, paid once per request; the
100 ms floor remains the binding limit as claimed, and because decision 3
shows the achieved round time beside the values, the cost is visible rather
than hidden.

**The loop's timer is the interface's; its rules are the shell's.** The
`LiveReadService` owns the set, the order, the floor, the time cap, the
failure counting and the samples; the interface asks for one step at a
time. A step that arrives sooner than the floor allows is refused, so no
interface — or fault in one — can make the product ask a bus faster than
decision 3 permits. This keeps the per-request lock of decision 4 exact,
keeps the whole loop testable without a thread, and lets the bench
end-to-end test drive a run deterministically on every commit. What
decision 8 places in the shell — the composition of `prepare` and the
adapter service per request — is in the shell.

**Decision 5 was not true until 2026-09-12.** The run recorded its samples and
the intake ignored the run: a tester's live session contributed no evidence.
Now each entry of the set keeps the record of its last completed request in
the shape a single module read leaves — the same builder, `read_record`,
serves all three — and the intake reads it through the same path, under
the name `live_read_runs[i].set[j]`. One record per entry, not per sample:
the module answering at that address on that route is proven once, and
repeating the request proves nothing new. Found by the review of the ADRs
against the code, recorded here because the decision said otherwise for
two days.

Nothing else changes: `LIVE_READ` is `READ_ONLY`, the set is chosen from
the library's readable identifiers and never typed, at most sixteen
entries, one request in flight, no `0x10` and no `0x3E`, an entry that
fails three rounds running is dropped with its reason, and every sample
carries the validation the single read carries — `SYNTHETIC` on the bench.

## Amendment, 2026-09-12: the series leaves as a spreadsheet

Decision 5 made every sample part of the session bundle and said nothing
about what a person does with it. A tester who watches a value move wants
that series in a spreadsheet, not inside a JSON document, and the matrix row
said as much: *recording to a file, CSV export — partly; every sample in the
report, no CSV yet*.

The export is a **rendering of what the bundle already holds**, not a second
record of it. The bundle stays the evidence; the file is for the person with
a spreadsheet. Concretely:

- `LiveReadService::samples_csv` writes one header and one row per parameter
  per sample, in the order they were read: `at_ms`, the module, the
  identifier, the parameter under SDD's own name, the value, the unit, the
  state or the decoder's note, the response bytes, and `worth` — what the
  reading is worth, the route's validation state or `SYNTHETIC` on the
  bench. Every row carries that last column, so a row pasted anywhere still
  says what it is.
- A sample that carries no decoded parameter is one row all the same, with
  the module's refusal or the failure where the value would be: a silence is
  a reading.
- Fields are quoted only where a spreadsheet would misread them — SDD's
  parameter names carry commas — and quotes inside are doubled.
- The file is written when the person asks, from the run that is still in
  hand; it is not streamed during the run and nothing is written to disk
  while a run is going on.
- It goes through the one command that writes files, so `ADR-0020` holds:
  **on the bench nothing reaches the disk**, and the refusal is the same
  sentence as for a session report.

No new operation, no new safety class: `LIVE_READ` is unchanged, and
`SAFETY_BOUNDARIES.md` gains a note, not a row.

## Amendment, 2026-09-17: the visual layer, and whose the limits are

The decision left the visual layer for after the plain table and the first
real report. The owner did not wait for the report: he researched how
workshop tools show live data, rejected a first attempt that drew a row of
gauges, and set the shape himself. Recorded here because it fixes three
things the operation's screen holds to from now on.

1. **The table is the master view.** Tiles and the one chart are marks on
   its rows, not lists of their own, so nothing is shown twice. Every marked
   parameter is drawn over the same axis of time, each to its own span; rows
   at zero are hidden until asked.
2. **The limits are the operator's.** The library records no normal or
   display range for any of its 15,281 parameter records — checked — so the
   application draws none and states no threshold of its own. A person sets
   warning and alarm limits on a tile; they are kept on the machine, never in
   the library or the report; one starter suggestion, the battery's 11.5…15 V,
   is marked as ours. The same limits colour the instrument panel — the
   speedometer, the tachometer, and between them what crossed a limit, or the
   key readings while nothing has — as red and amber arcs.
3. **A reading is shown as its converter defines it:** with the decimals of
   the step, and with the unit as a symbol in the interface language; SDD's
   `int` means «no unit» and shows nothing.

No new operation, no new safety class. What outranks the visual layer is
unchanged: the first real tester report, because the read path under it has
never met a vehicle.

## Amendment, 2026-09-19: the instrument panel's two parameters read themselves

- Status: **Accepted, 2026-09-19** — on the owner's word («так, ти маєш
  рацію»), at the screen, after the panel gained its needles.

### What changes

1. **The run of the two dials starts without a click.** Once the survey
   names the vehicle speed and the engine speed — exactly those words, the
   engine controller's own first — and the adapter is connected, whichever
   comes later, a run of those two starts by itself and the panel shows.
   Once per survey: a run the person stopped stays stopped, and the time
   cap of decision 3 ends it as it ends any run; nothing starts it again but
   the person, from the caption or from *Start*.

2. **The caption under a dial is its switch.** Released, the parameter
   leaves the set; pressed, it joins. During a run a click stops the run and
   starts it again with the set as it now is — the shell's own rule already:
   a new run replaces the previous one, and the previous one is recorded.

3. **Nothing else moves.** The floor, the cap, the per-request lock of
   decision 4 and the report of decision 5 are as they were; the run
   interleaves with any other operation on the bus one request at a time,
   as decision 4 allows. That interleaving has met no car: on a car it is
   twice the traffic, the run's ten requests a second beside the operation's,
   and if the testers report trouble the fallback is a pause of the run for
   the operation's duration, which this amendment does not build.

### Built, 2026-09-19 — `IMPLEMENTED / FIXTURE_TESTED`

In the live read panel, with the dials' entries resolved by
`dialEntries` in the controller module; tested in the interface — the seed,
the start on the adapter's arrival, once per survey, the switch during a
run — and nowhere on hardware.

## Amendment, 2026-11-15: the identifiers SDD qualifies to the car come first, and only they start the dials

- Status: **Accepted, 2026-11-15** — on the owner's word («робимо 1.2.9 за
  твоїм планом»), the morning after the first car answered.

### What the car showed

The first tester's L319 of MY10, V8 petrol, 2026-11-14 (`CURRENT_STATE.md`):
the two dials started themselves, as the amendment of 2026-09-19 says, on
the first identifiers the survey named "Vehicle speed" and "Engine speed" —
`0xDA02` and `0xDA48` of the PCM — and the PCM declined both, six times,
`RequestOutOfRange`. The survey offered that PCM 104 identifiers; most come
from SDD's module-qualified catalogue, which lists a parameter for every
PCM of every car, and a further 5,687 bit-packed parameters SDD qualifies
to a programme, a year and an engine had been exported as if qualified to
the module alone (F9, corrected the same morning). SDD's own data for that
car names twelve PCM identifiers. The interface showed all 104 alike.

### What changes

1. **Every readable identifier says who SDD qualified it to.** The
   resolver marks an identifier `vehicle` when a record behind it is
   qualified to a programme, a year marker, an engine or a sub-type — SDD's
   own statement that this car has it — and `module` when every record
   behind it is qualified to the module type alone. Nothing is dropped:
   a module-wide identifier is still offered, labelled. The mark travels in
   the survey's readable list (`ReadableIdentifierSummary.qualification`),
   read as `module` from older session files.
2. **The chooser offers the car's own first.** In every module's table the
   identifiers SDD qualifies to this car come first, under their label,
   the module-wide ones after; the module's count says how many of each;
   *Choose these* fills the set in that order, so the sixteen places go to
   the car's own before the catalogue's generalities.
3. **Only the car's own start the dials.** The run of the two dials
   (amendment of 2026-09-19) picks the speed and the engine speed among the
   `vehicle` identifiers alone. Where none names them, the dials rest and
   the panel says so; the person can still choose any identifier by hand.
   A request a module may well decline is not sent unasked.
4. **Nothing else moves.** The floor, the cap, the lock, the report, the
   spreadsheet and the visual layer are as they were; no operation, no
   safety class, no byte on the bus changes. The qualification is read
   from the records' applicability as the exporter wrote it; it is
   knowledge, not protocol.

### What this does not decide

Whether SDD's module-wide parameters are served by a given module is still
a question only the module answers; the mark says what SDD states, not what
the car does. How SDD's own runtime chooses among its catalogues is not
documented anywhere this project has read (`docs/research/sdd/MODEL_YEAR_BREAKPOINTS.md`),
and is not asserted here.

### Validation

`IMPLEMENTED` / `FIXTURE_TESTED`: the resolver marks a programme-qualified
record `vehicle` and a module-only one `module`; the interface orders and
labels, fills in order, starts the dials from `vehicle` alone and rests
them where none qualifies. `VEHICLE_CONFIRMED` when the tester's next live
run on the twelve answers.

## Amendment, 2026-12-05: the shell keeps the cadence

Decisions 3 and 4 gave the cadence a floor in the shell and left the timer
in the interface. The timer is in the shell now (`run_driver.rs`): a run
that has started is stepped on a thread at the same 60 ms, against the same
floor and the same cap, whether or not the window is in front; the
interface reads the state. The same holds for the reads that walk a list
once — mileage, passport, configuration, battery. `FIXTURE_TESTED`: the
driver by its tests, each of the five runs on the bench in the built
application (`CURRENT_STATE.md`, 2026-12-05).

## Amendment, 2026-12-25: the keys stand over the list, and stay in view

On the owner's «Так, робимо». The first tester was asked twice for a minute of live
readings and sent two sessions without one (2026-12-20, 2026-12-23). In a window of
1366 by 696 the released build had "Start" under the tiles of all the modules, below
the screen before anything was ticked and after the last tick, and the lines he was
asked for in a list 190 px high, a quarter of the page wide.

1. **"Start", "Stop", the count of what is chosen and the pace stand over the list**
   and stay at the page's edge while it is scrolled.
2. **What is read comes right under them**, over the list. The "Start" a person
   presses takes them to it; a start the dials make moves nothing.
3. **An open module takes the whole width**, a value to a line, and shows ten at
   that height where it showed five.

`FIXTURE_TESTED`: one test, seen to fail first; and the letter's steps walked in the
built window of that size. "Start" is on the screen at each of them and the first
value is on it after the key; "Engine speed", the farthest of the four lines, is eight
turns of the wheel away where it was forty-one. That it was the page that stopped him
stays likely, not proved.
