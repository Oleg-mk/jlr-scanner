# ADR-0035: What a module will accept — listed, not sent

- Status: Accepted, 2026-09-16 (the owner's decision to begin the desk work
  of stage 2 before any tester's report arrives: "переписати правий бік
  довідника, скласти ADR, розвести операції по класах і обкатати їх на
  стенді можна все зараз, за столом").
- Decision: the halves of SDD's module catalogue this project has so far
  left behind — every identifier a module declares **writeable** or
  **controllable**, and every **routine** it declares it can run — enter the
  knowledge base as knowledge. Each record carries the service that would
  carry it, the diagnostic session it requires, and the security level
  standing in front of it where there is one. **Nothing sends any of them.**
  The request constructors stay absent, the architecture guard stays as
  tight as it is, and the product's behaviour on a car does not change by
  one byte.
- Reason: the product today cannot answer "can this gearbox reset its
  adaptations?" — not because the answer is forbidden but because the data
  was never taken. That is a gap in knowledge masquerading as a boundary.
  Recording it does three things at once: a person reading a module learns
  what that module is for; the roadmap's stage 2 stops being an estimate and
  becomes a list with numbers; and the boundary becomes visible, because
  every such row says in the same breath that this build will not send it.
- Consequence: `sdd-ingest` reads `ACCESS_PARAMETERS` and
  `ROUTINE_IDENTIFIERS` from the per-module indexes it already opens for the
  readable half. Three claims join the store — a writeable identifier, a
  controllable identifier, a routine — each with its service, session and
  security reference. The knowledge library grows; no crate gains a way to
  transmit anything.

## What SDD says, measured

Read on 2026-09-16 from `CURRENT_JLR_XCL_XML_DATA_XML/Xml/*/MDX_*.xml` —
1,790 documents over 53 programme-years and 102 kinds of module:

| declared | entries | service |
| --- | --- | --- |
| `READABLE` | 8,004 | `0x22` ReadDataByIdentifier |
| `WRITEABLE` | 2,294 | `0x2E` WriteDataByIdentifier |
| `CONTROLLABLE` | 124 | `0x2F` InputOutputControlByIdentifier |
| `ROUTINE` | 8,144 entries, **253 distinct routine numbers** | `0x31` RoutineControl |

**Corrected on 2026-09-16, the same day.** The `READABLE` row counts every
`<READABLE>` element in the 1,790 documents, and they do not all belong to an
identifier: 6,576 stand under a `<DID>`, which is what `0x22` carries, and the
other **1,428** stand under a `<MEMORY_AREA>`, which is `0x23`
ReadMemoryByAddress — a service this product does not use and did not take.
The three rows this decision is about are unaffected: every writeable and
controllable element belongs to a `<DID>` and every routine to a `<ROUTINE>`.
The routine row counts entries; 49 of them repeat a number already declared
in the same document, so 8,095 routine records are written, not 8,144.

A first count of these, taken with regular expressions, reported 6,588
readable, 2,300 writeable and 8,279 routines. It was wrong on three of the
four: the pattern for an identifier missed documents whose element shape
differed, and the pattern for a routine spanned across neighbouring
elements. The numbers above were taken with a parser and are corrected here
rather than quietly, because a measurement that hides its own mistake is
worth less than one that does not.

The shape is one element per access, beside the identifier it belongs to:

```xml
<DID ID="did_0453">
  <NAME>High Pressure Pump Control</NAME>
  <NUMBER>0x0453</NUMBER>
  <ACCESS_PARAMETERS>
    <READABLE     SERVICE_REFS="service_22" SESSION_REFS="session_01 session_03"/>
    <CONTROLLABLE SERVICE_REFS="service_2F" SESSION_REFS="session_03"
                  SECURITY_REFS="security_level_1" IOCP_REFS="iocp_00 iocp_03"/>
  </ACCESS_PARAMETERS>
```

and one element per routine, with SDD's own name for it:

```xml
<ROUTINE ID="routine_0406" SESSION_REFS="session_03">
  <NAME>Clear adaption values</NAME>
  <NUMBER>0x0406</NUMBER>
  <MAX_ROUTINE_RUN_TIME/>
  <RESTART_WHILE_RUNNING>no</RESTART_WHILE_RUNNING>
</ROUTINE>
```

Three facts the numbers settle, which were guesses before:

- **The session is the gate, and it is not the exception.** Every one of the
  2,294 writeable and 124 controllable identifiers names `session_03`, the
  extended diagnostic session; 33 writeable also allow the default session,
  and nothing is writeable or controllable in the default session alone.
  Stage 2 therefore begins with `0x10 03` and with keeping that session
  alive, not with the write itself.
- **Security stands in front of a minority, not the majority.** Of the 2,294
  writeable identifiers, **628** name a security level; of the 124
  controllable, **24**; and 114 readable ones name one too. So about three
  writeable identifiers in four, and five controllable in six, are not
  behind JLR's seed and key. The wall is real and it is narrower than
  assumed.
- **A third of the routine entries are already known to this project.**
  Routine `0x0202` appears 1,528 times: it is the on-demand self test that
  `ADR-0032` already lists and does not run. `0x0404`, VIN Learn, appears
  1,308 times. The remaining 251 numbers are new knowledge.
- **Seven documents carry a second section.** Two `MDX_PCM.xml` — X152 and
  X351, both `201600` — hold two `<ROUTINE_IDENTIFIERS>`, and five
  `MDX_AHCM.xml` hold two `<DATA_IDENTIFIERS>`. The adapter reads every
  section rather than the first of each; the first export, which read only
  the first, lost two routines and said nothing about it.

## What this is not

It is not permission. `SAFETY_BOUNDARIES.md` is unchanged: every operation
in the product stays `READ_ONLY`, `VOLATILE_CONTROL` and `SERVICE_ROUTINE`
stay unused, and `FORBIDDEN_PROGRAMMING` stays forbidden. The guard in
`scripts/check-architecture.mjs` still fails the build on
`RoutineControl`, `WriteDataByIdentifier`, `SecurityAccess`,
`diagnostic_session_control` and `tester_present` in the live path, and this
decision does not touch one line of it. Sending any of these needs its own
ADR, its own safety class, its own confirmation in the interface, and the
guard loosened in the same commit that authorises it — visibly, in the
history, never by drift.

It is also not a claim that any of it would work. A declaration in SDD's
catalogue is `documented` evidence that JLR says a module accepts something.
Whether a given car answers is `VEHICLE_CONFIRMED`, and no car has answered
anything yet.

## Precedent

`ADR-0032` did exactly this for the self tests: 1,153 declarations listed
with SDD's own words, timings and instructions, and not one run. The class
of the operation is what keeps listing and doing apart. This decision
extends the same separation to the rest of the catalogue.
## Run in on the bench (2026-09-16)

The owner's fourth desk task. The list was walked where it can be walked
without a car, and the walk was made to prove something.

The bench (`ADR-0020`) now carries a module index of its own, so a bench
session shows SYNTHMOD's six declarations — one output it lets be driven,
three routines it runs itself, two identifiers it takes a value for — each
with its service, its session, the security level standing in front of it,
its run time and the class it would cost, in the same words the panel uses
for a real car. A module that declares none is given none.

The run-in proper is the other half. The bench vehicle keeps a tally of every
service it is asked for, taken at the end of the line, where a car would take
it. One whole session — survey, identifier reads, fault codes, the module
passport, the configuration file, the battery, the odometer, live reading,
standard OBD current data and stored codes, the K-line modules, a capture and
the report preview, with the writes, controls and routines listed on screen
throughout — asked the vehicle for exactly four services:

| asked for | what it is |
| --- | --- |
| `0x01` | J1979 mode 01, current data |
| `0x03` | J1979 mode 03, stored codes |
| `0x19` | ReadDTCInformation |
| `0x22` | ReadDataByIdentifier |

and for nothing else. None of `0x10` DiagnosticSessionControl, `0x11`
ECUReset, `0x27` SecurityAccess, `0x2E` WriteDataByIdentifier, `0x2F`
InputOutputControlByIdentifier, `0x31` RoutineControl, `0x34`/`0x36`/`0x37`
transfer or `0x3E` TesterPresent reached the vehicle.

That is what `scripts/check-architecture.mjs` says statically, said from the
other end: the guard says the constructors are not in the live path, and the
bench says the vehicle was never asked. It now runs on every commit. The
interface is held to the rule `ADR-0032` set for the self tests — everything
declared is shown with what it would cost, and nothing on the screen can set
it going — and a test of the panel says so.

## Amended 2026-12-09: whose document it is, and which engine's

On the owner's word («Пункти 1–3»), from two findings of 2026-12-08 read
against the issued library and SDD's own data.

**Whose.** The adapter took the module from the document's header,
`<SHORTNAME>`, alone. In 72 of the 1,764 documents that declare an operation
SDD's header names another module than the file. In 56 of them SDD's own
module list for that programme-year names the file's module: the petrol
engine controller's `MDX_PCM_P` and `MDX_PCM_P_GTDI` headed `PDM` in 23
documents, the right blind-spot module's headed `SODL` in 24, and nine more
of the kind. So in stage 2's service mode the passenger door module of 22
programme-years offered the reviewed `0x4024 Oil Change Reset` and `0x0406
Reset All Adaptions`. Now the file's module stands where the programme-year's
module list names it and the header names another; elsewhere the header
stands - the 13 `MDX_SCR` documents, headed `PCM`, stay the PCM's, since no
SCR module exists in any module list, and three `MDX_SODR` of years whose
list names neither blind-spot module stay as headed. The evidence of every
moved record says what the header said. (Corrected 2026-12-15: this said 59
and 27, counting those three as moved, and seven for the nine; the export
always moved 56.)

**Which engine.** The engine controller's documents are split by fuel in
SDD's file names, and nothing carried the split: the diesel document's
resets - `High pressure fuel system adaption clear`, `Reset water in fuel
level` - were offered on the first tester's petrol V8. The contents agree
with the names (particulate filter and driving-style counters in `_D`, the
direct-injection fuel pump in `_P`), and so does SDD's configuration menu:
every item that runs a `_D` routine is qualified by a diesel engine. It
runs `_P` routines on diesels in three programme-years too (L320 and L322
of 2010, X250 of 2008: fuel prime, lift pump, adaption clear). So a
`MDX_PCM_D…` document serves the programme-year's diesel engines (from its
PCM definitions), a `MDX_PCM_P…` one its other engines, and each also every
engine the menu runs its routines under. That D is diesel and P is petrol
is this product's reading of SDD's file names, held against the two
sources above; it is not a statement of SDD's.

**What runs.** A declaration narrowed to engines is listed whatever the
car's description says, and runs only on a car whose engine is stated and
is one of them: with no engine stated it is shown and not run, and the run
guard of stage 2 refuses it in the same words. The plain `MDX_PCM` and
every other module's documents serve every engine, as before.

Built and checked the same day; see the journal entry of 2026-12-09.

## Amendment, 2026-12-19: which car a folder of module documents is of

A module's index names no car; the folder it sits in does, and the exporter
read the programme and the year marker out of the folder's name. On three
programme-years the name is not the car's marker: the Discovery 3 of `MY05`
reads `L319_200400`, the XK of `MY06_5` reads `X150_200650`, the Range Rover
of `MY04_5` reads `L322_200400`. Everything taken from those folders - what a
module accepts, its resets, its self test, how SDD runs them, the bytes of its
battery values - was filed under a marker no car carries, so on those cars
nothing of it applied and no self test or reset could be run. A count of the
year marks of every part of the library against the platform documents found
it.

SDD's own list of documents per car says which folder each car reads. The
exporter takes the programme and the marker from there, and from the folder's
name only where the list is not at hand or does not name the folder. The same
list files the older Jaguars' folders under the programme their platform
documents carry (`X204_200400` is the X202 of `MY04`).

It is in the library, not in the application: the copies issued until
2026-12-15 carry the old marks, and those made from the export of 2026-12-19
do not. `FIXTURE_TESTED` on the corpus; no car.
