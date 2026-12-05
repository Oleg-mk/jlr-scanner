# Journal — the roadmap as it stood until 2026-12-05

`ROADMAP.md` as it was in the repository on 2026-12-05, moved here word for
word when the roadmap was rewritten to hold only what is ahead. Everything
below the line is that file, its own title included.

Other documents cite it as `ROADMAP.md` with a phase (F9 to F26), a
milestone (M1 to M6), a gate's paragraph or a status by date; they mean the
text here. Closed: nothing is added.

---

# Roadmap

`CURRENT_STATE.md` records what is done. This file records **what is next and why
in that order**. Both are store of record. Neither may live only in a chat
session, an issue tracker, or an assistant's context window.

Update this file whenever a gate opens, a priority changes, or a phase closes.
If an entry has no open gate and no pending owner action, it is ready to start.

## What this product is

**ProwlOne replaces SDD. It is not a scanner.**

That distinction decides almost every downstream question, so state it plainly.
A generic OBD-II scanner is a commodity: any inexpensive Wi-Fi or Bluetooth
dongle paired with a phone already reads standard modes on any car. Competing
there adds nothing. The value of this product is the capability SDD has and a
scanner cannot reach — every module on every bus, manufacturer-specific
diagnostics, and JLR knowledge — delivered without SDD's operational misery.

The owner's own comparison, recorded 2026-09-01: a V-GATE Wi-Fi/Bluetooth OBD-II
interface pairs with any phone in minutes, while the MongoosePro JLR requires
installing SDD on a dedicated Windows 7 laptop. **The hardware was never the
problem; SDD as software is.** The Mongoose is good hardware trapped behind a
bad stack.

The product thesis follows: *professional J2534-class JLR diagnostics that start
as easily as plugging in a cheap dongle.* Modern native application, automatic
adapter discovery, no virtual machine, no legacy Windows, no install ritual.

Generic SAE J1979 remains a baseline capability for vehicles with no JLR
knowledge yet. It is not the product and must not become the centre of a phase
plan.

## Version numbers, decided 2026-09-17

The owner's rule: the first number is the product, the second is the stage,
the third counts the builds within it. 1.1.x is stage 1 built and in the
testers' hands; stage 2, once it is authorised, will be 1.2.x, and stage 3
1.3.x. 1.0.x were the builds before stage 1 had its face; 1.1.0 is the
first build after the visual layer of F15 closed the last open row.
1.2.0 (2026-09-19) is the first build of stage 2: step 1 of `ADR-0036` — the
service mode, the clear of the codes, the collective clear — complete on the
bench end to end. Its installers went to the owner alone (decision 8) and
the testers stayed on `release-1.1` until 2026-10-12, when the owner made
1.2.x the testers' line too, with his warning that a write to the car is at
the tester's own risk (decision 8, amended).
1.2.1 (2026-10-01) is the second: step 2 of `ADR-0036` — the on-demand
self test, with the module's codes read again once it has ended — the
MOST modules of the L319, L320 and L322 of MY10 by their own address
(`ADR-0039`), and a Mac that shows one adapter instead of its two port
names. To the owner alone, as 1.2.0.

**Publishing, decided 2026-10-12 and settled 2026-11-15.** Since 1.2.3 every
build goes to the public repository's Releases page as a pre-release, the
library never with it. On 2026-11-15 the owner closed the per-release
question: the decision to publish was taken once, so a release is published
as soon as CI has built it and its sizes and SHA-256 are recorded in
`CURRENT_STATE.md`, without asking again. What still waits for his word is
the release itself - the version bump.

## Scope, decided 2026-09-01

The owner selected staged scope. Later stages are **declared direction, not
current work**, and none may be started early.

| Stage | Contents | Status |
| --- | --- | --- |
| 1 | Full read-only diagnostics: all modules on all buses, DTC read, live data, ECU and software identification, CCF read | **CURRENT SCOPE** |
| 2 | Service functions: service-interval reset, adaptations, actuator tests, DTC clear | **AUTHORISED 2026-09-18** — `ADR-0036`: four steps, one operation class at a time, versions 1.2.x; installers to the owner alone until 2026-10-12, to testers too since (decision 8, amended) |
| 3 | Configuration and programming: CCF write, module configuration | future direction |

Stage 1 keeps `SAFETY_BOUNDARIES.md` and `ADR-0005` unchanged. Every operation
stays `READ_ONLY`; everything else stays unavailable.

Stage 2 introduces the first write operations and requires new safety classes, a
new ADR, and explicit in-application confirmation per operation. `ADR-0036`
(2026-09-18) is that ADR: a service mode switched on per session behind a
consent, one confirmation per operation, the extended session opened and
left, every operation recorded, and the guard loosened one service at a
time in the commit that adds the operation.

Stage 3 collides with `ADR-0005`, which prohibits firmware programming. Reaching
it would require an ADR that explicitly supersedes `ADR-0005`, taken as a
deliberate decision. **It must never happen by gradual scope drift.**

Design consequence for stage 1: do not architect in a way that makes stages 2
and 3 impossible, and do not architect as though they are already approved. Keep
write paths absent, not merely disabled.

## Knowledge sources, decided 2026-09-01

All three are in scope and they are not interchangeable. F5 evidence
classification applies to each.

**1. SDD's own diagnostic data — the breadth driver.** JLR already compiled the
module, identifier, and routine definitions this product needs. Extracting them
as `documented` class evidence is the only realistic way to cover the SDD-era
fleet without access to hundreds of cars. `README.md` already permits SDD as a
research reference; it must never become a runtime dependency, a bundled asset,
or a redistribution.

**2. Captures from community testers — the validation layer.** Real responses
from real vehicles confirm that SDD-derived definitions behave as expected. This
is what turns `IMPLEMENTED` into `VEHICLE_CONFIRMED`, and nothing else can.

**3. Public documentation and community sources — supplementary.** Wiring
diagrams, published DTC tables, forum captures. Secondary sources under F5,
never promotable to primary evidence.

The bottleneck is real: the knowledge base holds two artifacts totalling about
5 KB, one of which is a negative golden. Source 1 moves that number by orders of
magnitude; source 2 makes it trustworthy.

## Gates

| Gate | State | Blocks | What closes it |
| --- | --- | --- | --- |
| `G2` signing identity | `DECIDED 2026-09-03 — Ukraine, individual entrepreneur (ФОП)`; certificate not obtained and, since 2026-09-09, not being sought at all — the free route included | nothing since 2026-09-05: the tester programme runs on the unsigned build, the certificate improves it later | the owner obtains an RSA code-signing certificate from a Microsoft Trusted Root CA — OV under the sole-proprietor procedure or IV in his own name — then F12 wires it into CI; see `F3_1_WINDOWS_SIGNING.md` |
| `G1` owner vehicle access | `DECLINED_BY_OWNER` | nothing; superseded by the tester programme | closed by decision |
| `G3` adapter class | `DECIDED — J2534 / MongoosePro JLR class` | nothing | closed by the SDD-replacement thesis |
| `G4` distributing SDD-derived knowledge | `DECIDED 2026-09-03 — named testers only, separate from the installer`; every copy stamped since 2026-09-05 | nothing; the tester programme hands the library to each named tester | closed by decision, see below |

### `G1` — owner vehicle, closed

The owner will not use his own X250 as a development test vehicle. The car is
in daily use and operationally critical; recovering a disabled vehicle by tow truck to
Ukraine costs more than buying another Jaguar at home. A successful test yields
one data point; a failed one strands the owner in a foreign country.

Do not re-propose owner-vehicle validation. Validation comes from community
testers instead.

### `G3` — adapter class, closed

Target J2534-class hardware, MongoosePro JLR first. ELM327-class adapters cannot
reach modules outside standard OBD-II addressing, so they cannot serve an SDD
replacement regardless of how common they are. Adapter *ease of use* is a
first-class product requirement; adapter *breadth downward* is not.

### `G2` — signing identity, decided

The owner is an individual entrepreneur (ФОП) registered in Ukraine. That
settles the path: Azure Artifact Signing Public Trust (Option A) is closed,
because its organisation list does not include Ukraine and its individual
path is limited to the United States and Canada; Option B stands. A
Microsoft Trusted Root CA issues either an OV certificate under the CA/B
Forum sole-proprietor procedure, validated against the state business
register, or an IV certificate validated on the person; either is RSA and
satisfies Smart App Control. Which of the two a given CA applies to a
Ukrainian ФОП is the first question F12 asks that CA. Accounts, identity
verification and the purchase are the owner's own actions; this project
prepares the pipeline and never performs them.

### `G4` — distributing SDD-derived knowledge, decided

The owner said yes and asked for a reasoned form. The decision: **the
exported library is handed to named testers only, as a separate folder, and
is never bundled into the installer.** The manifests are derived records, but
they carry SDD's parameter names and fault descriptions as excerpts, so a
public installer containing them would redistribute JLR's text to anyone who
downloads it. A folder given to a named tester under the tester programme's
terms keeps the public artifact clean, limits exposure to people who have
agreed to those terms, and costs no code: the application already loads a
directory. `RedistributionStatus::RestrictedMetadataOnly` on every SDD-derived
source stays as it is. This is a product decision, not legal advice, and the
owner can tighten it at any time.

## Path to the first live vehicle test (written 2026-09-03)

The finish line, in the owner's words: a finished application on a computer
that a MongoosePro JLR connects to a live car for tests. This section is the
plan to that line, ordered, with what is done, what each step needs, and the
two decisions only the owner can take. Sizes are relative (S, M, L), not
dates.

### Where the product stands today

Everything below was implemented and tested offline until 2026-11-14, when
build 1.2.8 read the first tester's Discovery 4 (L319 MY10): frames in a
listen-only capture of each bus, 28 of 39 modules answering the fault-code
read on both buses, fault codes in five of them agreeing with SDD and the
tester's Autel on the same car. The read path is `VEHICLE_CONFIRMED` for
those 28 modules; the eleven silent ones are a question to the data, not a
refutation; the knowledge records wait on the report intake
(`CURRENT_STATE.md`, 2026-11-14 evening). The states below are updated to
that day.

- **Adapter.** Discovery, connect, board identity over the inbox `usbser`
  driver on Windows 11: hardware-confirmed. The same over the MongoosePro
  package's own driver, where every SDD machine keeps the cable
  (`ADR-0041`): hardware-confirmed on the first tester's SDD laptop,
  2026-11-12. Both CAN routes (`hs-can` 6/14 at 500 kbit/s, `ms-can` 3/11
  at 125 kbit/s) implemented and opened on a car twice that day, with no
  module answer: the transmit path was abandoning every request on the
  adapter's own acknowledgement, and one unexpected frame then put a whole
  session one answer behind (`docs/evidence/TRANSMIT_PATH_AUDIT_2026-11-12.md`).
  Rebuilt under `ADR-0042` (2026-11-13): the acknowledgement recorded, every
  answer matched by command and sequence, the adapter's trace in every read
  record; held for a whole session on the tester's car the same day. That
  session settled the shape of the exchange — every transmit acknowledged
  (`0x100`, eMsgQueued) and completed on the bus (`0x106`, iMsgTxDone, by
  the library's own status table, 2026-11-14) — and showed the firmware
  handing the host no frame on either bus, even to a listen-only channel.
  The filter table's PASS entry, accepted by the owner's bare adapter on
  2026-11-14, is on every CAN channel since `ADR-0043` (built the same day,
  `FIXTURE_TESTED`; on the bare adapter 450 listen-only opens on both
  buses and build 1.2.8's 29 reads on diagnostic channels, every entry
  accepted). **The tester's car answered the same day**: 20,259 frames in
  ten seconds of HS-CAN and 5,399 of MS-CAN in listen-only captures, and
  28 of 39 modules answering "Check all modules" on their own identifiers
  — the entry was the missing piece, `ADR-0043` is `VEHICLE_CONFIRMED`
  on both buses, and the Windows 10 capture is not needed. The whole
  adapter path — discovery, the vendor's driver, both routes, the entries,
  the transmit, the module's answer, the close — is `VEHICLE_CONFIRMED`
  on an L319 of MY10.
  **Amended 2026-11-30:** the pass-all entry's cost came due on the first
  session of 1.2.11 — the adapter choked on a busy bus (`0x204
  eOutOfBuffers`, a close unanswered, every later open refused `0x0E`),
  as the same tester's 1.2.9 sessions had shown more mildly. A channel
  opened for one module now listens behind a narrow entry (its response
  identifier under a full mask), the pass-all pair is the fallback with
  the record saying which answered, a choked adapter is recovered once
  per operation on the record, and the record times its stages. Built the
  same day. **Decided 2026-12-01** by the tester's first session on 1.2.12,
  engine running: 28 of 39 modules behind their narrow entries, the PCM in
  0.7 s, no `0x204`, no `0x0E` — `VEHICLE_CONFIRMED`; the recovery not
  needed, `FIXTURE_TESTED`.
- **Knowledge.** The whole SDD 169 corpus exported: 45 programme documents,
  126,706 records — addressing, buses, 15,281 identifier definitions with
  units, 93,521 fault-code descriptions. The application loads it as a data
  library in seconds.
- **Survey.** For a described vehicle, every module the data knows, with its
  route and the reason when it cannot be reached. Fleet-wide: 617 modules on
  documented routes, 454 on a hypothesised route awaiting a tester's first
  read, 360 waiting on `normal_fixed` identifier derivation, 274 on buses not
  yet bound.
- **Reads.** UDS ReadDataByIdentifier and ReadDTCInformation prepared from
  the plan and executed offline; the live Mongoose path implemented and
  tested against a scripted adapter and, since 2026-11-14, against a car:
  ReadDTCInformation answered by 28 modules of an L319 MY10 on both buses,
  seven fault codes in five of them, `VEHICLE_CONFIRMED` for those
  modules. ReadDataByIdentifier reached the PCM the same day and was
  declined (RequestOutOfRange) for the two identifiers the dials chose:
  the module answers, and the data's question was answered on 2026-11-15 —
  the catalogue over-generalised 5,687 parameters, corrected, and the
  chooser now tells SDD's own identifiers for the car from the module-wide
  ones (`ADR-0022` amended). The F8 J1979
  calibration read on the X250 profile, the mileage survey, the passport,
  the configuration file and the battery read have still met only the
  bench.
- **Capture.** Listen-only recording of a J1962 pair, saved as a `captured`
  fixture: the tester's zero-risk first contact, and on 2026-11-14 the
  first evidence of a bus from a car — both pairs of an L319 MY10, every
  frame 11-bit, `captured_listen_only_bus_activity_not_module_confirmed`.
- **Installer.** CI builds an unsigned Windows NSIS installer on every push
  and, since 2026-09-05, an unsigned universal macOS disk image. The unsigned build runs after
  SmartScreen's per-file "Run anyway" on Windows 10, and on Windows 11 without
  Smart App Control; since 2026-09-05 that is what testers get, with the
  prompt explained in `TESTER_GUIDE.md`.

### Milestones, in order

Status on 2026-09-05: M1 done, M2 done, M3 first half done; M4 deferred
(signing is an improvement, not a gate, by owner decision of 2026-09-05);
M5 and M6 next — the working unsigned build and the library go to named
testers, and the first step that needs a car. `CURRENT_STATE.md` has the
resume notes.

Status on 2026-09-17: every function declared for stage 1 is built — the
last row the capability matrix held open inside the stage, the visual layer
of F15, closed that day — and the owner named the state: «з нашого боку
закрита умовна теорія. зараз чекаємо підтвердження практикою» — the theory
is closed on our side, what remains is confirmation by practice. The stage
is not closed: the multi-module read path has never met a car, the
map-converter scale waits on a tester's read of one quantity through a
linear and a map identifier, and F14's second slice waits on the adapter
and the first early Range Rover. M6 closes it, and nothing built at the
desk can.

Status on 2026-11-14: the multi-module read path has met a car. The first
tester's Discovery 4 (L319 MY10) answered build 1.2.8 — frames on both
buses, 28 of 39 modules, fault codes in five that agree with SDD and his
Autel — after three sessions that drew nothing and the two records that
found the cause in the code (`ADR-0042`, `ADR-0043`). M6's first car of the
two-bus era is done; the 2014-and-later car is still ahead. What follows,
in the owner's order: the analysis of the session file to the end — the
eleven silent modules against the data, the identifiers for the live read,
the seven codes' descriptions against the library — and the report intake
(M2) run on it, which is what raises the library's records; then build
1.2.9 with the reads only the bench has seen so far, on a car that
answers.

*The same night, the analysis done (`CURRENT_STATE.md`, 2026-11-14 evening):* the
data has no fitment for a module, so the eleven stay a question for the car
configuration read and for the tester's SDD; SDD's twelve identifiers
qualified to L319 MY10 V8NA are the live set for the next session, where
the picker today shows 104 module-wide ones alike; six of seven codes have
SDD's description and `P1806` its help screen; the intake confirmed 30
reads and was copying the adapter's serial from the capture note — fixed
the same night, before its manifest is placed in any library. 1.2.9
carries that fix, the qualified identifiers told apart if the owner says so, and the
tester's record of the reads only the bench has seen: configuration file,
passports, mileage, battery, the live run on the twelve, standard OBD.

Status on 2026-11-15: 1.2.9 prepared (`CURRENT_STATE.md`). The owner's rule
for the tester — one task that closes many questions, one reinstall — so
the build and the re-issued library travel together. Underneath, the F9
catalogue was corrected: SDD's "Fully Qualified Bit" parameters carry their
programme, year and engine on the parameter, and the export had read them
as valid everywhere since 2026-09-02; the tester's PCM now offers 92
identifiers, sixteen qualified to his car, where it offered 104 with
diesel rows among them. `ADR-0022` amended: the qualification travels with
every readable identifier, the car's own first, the dials from them alone.

**M1 — an application a tester can use without knowing SDD (F11, size L).**
Today the vehicle is described by typing SDD's programme name and breakpoint
marker; the module list shows identifiers, not values; fault codes show
without their descriptions. M1 closes that: a programme and model-year picker
built from the loaded library instead of free text; fault codes joined to the
descriptions F9 already holds; identifier values decoded with units from the
catalogue's encodings and converters; one session flow — connect, describe
the car, survey, capture, read, save — with one report bundle; every
unsupported case shown with its reason; finished presentation. VIN decoding
stays deferred: the picker does its job for testers. *Done 2026-09-04
(`F11_TESTER_APPLICATION.md`): the picker, the wording join, the value
decoding with named states, the guided session flow, the single session
report, and the vehicle network drawn as SDD draws it — buses as lanes,
modules as nodes — with every state explained and a read-only check of every
module; then VIN decoding with SDD's own tables, module names from SDD's text
database, and an interface in English, Russian and Ukrainian with SDD's
data text following into Russian. Open: the map-converter scale.*

**M2 — reports become evidence (F13 intake, size M).** A tester's saved
report — survey, captures, module reads — is turned into `Captured` knowledge
records by a small tool: a route hypothesis confirmed or refuted, a response
recorded, a validation state raised. This is the mechanism that turns the
454 hypothesised modules into reachable ones, and the only thing that ever
raises a claim to `VEHICLE_CONFIRMED`. *Done 2026-09-04
(`F13_REPORT_INTAKE.md`, ADR-0016): the intake confirms what an answer
proved, records what it did not, and never refutes on silence alone; a
confirmed route shows as reachable and capture-validated. Awaiting the first
report.*

**M3 — coverage that needs no car (size M).** Derive `normal_fixed` 29-bit
identifiers from the platform's prefixes and physical addresses with
ISO 15765-2 recorded as standards evidence; that returns L322 MY04.5–07 and
L319/L320 base to CAN reach, 360 modules. Bind the 2014-and-later medium-speed
buses once a tester's capture or read shows where they are reached. *First
half done 2026-09-04 (ADR-0017): 73 derived identifiers, reachable rows
617 → 688, each `Unverified` until a tester's answer confirms the
tester address. The medium-speed buses were hypothesised on
2026-09-05 from the owner's community statement (ADR-0015 addendum): 716
module rows now sit on hypothesised routes, 14 on unbound sub-networks;
confirmation waits on a tester's read (M6).*

**M4 — a signed installer (F12, gate `G2` decided; set aside 2026-09-09).** The owner obtains the
certificate as a Ukrainian ФОП — OV under the sole-proprietor procedure or IV
in his own name, from a Microsoft Trusted Root CA — following
`F3_1_WINDOWS_SIGNING.md`; CI signs. What that earns, stated correctly since
2026-09-09: Smart App Control gets an identity to trust and the uninstaller
can run. It does not silence SmartScreen — for an OV certificate, for Azure
Artifact Signing and, since 2024, for EV alike, reputation accumulates over
downloads and the first prompts are expected. macOS packaging follows the same
pipeline later. Since 2026-09-05 M4 no longer gates the tester programme, and
since 2026-09-09 it is not being pursued: the owner set the certificate aside,
free route included, and `F3_1_WINDOWS_SIGNING.md` records what would reopen
it.

**M5 — the library reaches testers (gate `G4` decided).** Each named tester
receives the exported library as a folder under the programme's terms; the
installer never contains it. The application already loads a directory, so
this is a distribution step, not a code one.

**Positioning, corrected 2026-09-05.** A community reply to the first
announcement (`docs/research/sdd/COMMUNITY_NOTES.md`) shows that for people
who accept an unofficial SDD build, SDD installs on Windows 11 in an hour and
does everything, writes included. The product is therefore not "a
replacement for SDD" to that audience today but a native diagnostic
application for Windows 10/11 and macOS including Apple Silicon — SDD's
depth per module, every module explained, evidence from tester reports —
read-only in this stage with the write stages declared above, and it must
say plainly what it does not do yet and what it will never do
(`FORBIDDEN_PROGRAMMING` only). MongoosePro clones are in use; their USB
identifiers and drivers are unknown to F3 and are the first thing to collect
from a tester.

**M6 — the tester programme and the first live tests (F13, size M).**
Safety and consent text, a plain statement of what the application does and
does not do, report submission. Two first cars are enough to validate the two
architectures: one two-bus-era car — X250, X150, X351 MY10–13, L319 or L320
MY10 onward, L405 MY13 — to confirm the documented routes, and one
2014-and-later car — L405 MY14+, L494, L538 MY14+, X760 — to confirm or
refute the gateway-relay hypothesis. Each first read yields the first
`VEHICLE_CONFIRMED` records the project has ever had. *The first car of
the two-bus era read on 2026-11-14: an L319 MY10, 28 of 39 modules on both
buses, the documented routes confirmed for every module that answered
(`CURRENT_STATE.md`). The 2014-and-later car is still ahead.*

F14, K-line for the early Range Rover's body modules and the Defender's
ABS and VIM, was to follow M6; on 2026-09-12 the owner brought
it forward ("робимо зараз, з внесенням необхідних правок; якщо будуть
проблеми — вирішимо на діагностиці саме цих старих авто"), and its first
slice is built (`ADR-0029`). After M6: the second slice's probe on the
adapter and the first such car; then, only by explicit owner decision,
stage 2.

### What "ready to connect to a live car" means, concretely

A signed installer that starts on Windows 10 or 11 without a virtual
machine, Docker or driver installation; a MongoosePro JLR recognised over the
inbox driver; the data library loaded; the car chosen from a list; the
survey shown; a capture and a fault-code read from at least the PCM completed
and saved as a report; every action read-only; every unsupported module
shown with its reason. M1, M4 and M5 make that true; M2 and M6 make it
worth doing.

### Interim runtime until the certificate exists (decided 2026-09-03, revised 2026-09-05)

**Revised 2026-09-05 by the owner.** The tester programme does not wait for
the certificate. The community should receive a working product first and
explanations second; its members already run SDD of their own as a matter of course,
so an unsigned build is not the obstacle it was assumed to be. Testers
install the unsigned CI build, `TESTER_GUIDE.md` names the exact Windows
prompt and what it means, and nobody is asked to switch off anything the
guide does not name. What follows in this section is the earlier, narrower
plan, kept for the record.

The certificate is deferred until the first real vehicle results. Until
then the unsigned installer that CI already builds runs on the owner's own
hardware only, and the first live sessions are a tester's car with the
owner's laptop, the owner operating. The library stays on that laptop, which
also defers `M5`.

The right machine for this is the owner's Windows 10 laptop: Windows 10 has
no Smart App Control, so the unsigned build runs after SmartScreen's per-file
"Run anyway", with no protection switched off. Turning Smart App Control off
on the Windows 11 desktop is the fallback, and only after confirming on that
build that the switch is reversible, as `F3_1_WINDOWS_SIGNING.md` records it
became in 2026. Two things must be confirmed on the laptop before a session:
that the MongoosePro JLR enumerates over the inbox `usbser` driver on Windows
10 as it does on Windows 11, and that the installer starts there.

The earlier line — no stranger installs an unsigned build — was withdrawn by
the owner on 2026-09-05; see the revision above.

### The two decisions that gate everything

| Decision | Blocks | What is needed from the owner |
| --- | --- | --- |
| `G2` signing identity | nothing since 2026-09-05 (was: any tester installing the application) | the entity type (individual or organisation) and the registered country |
| `G4` library distribution | any tester surveying a real car | whether and how SDD-derived manifests may be given to testers |

Both were taken on 2026-09-03: `G2` Ukraine, individual entrepreneur; `G4`
named testers only, separate from the installer. Later the same day the
owner deferred the certificate itself — account, identity verification,
purchase — until real vehicle results exist; see "Interim runtime" below. Neither needs a vehicle, an
account created by this project, or a purchase made on the owner's behalf;
the certificate itself is the owner's own purchase, for which F12 prepares
everything else.

## Proposed sequence

Owner confirmation required before starting. Nothing below needs a vehicle.

### F9 — SDD knowledge extraction and ingestion at scale (ungated)

**Started 2026-09-02. The surveyed SDD corpus is now fully ingested.** The
addressing, DID-catalogue, DTC, ODST, and DTC-index slices are implemented,
golden-tested, and have run against the real source. See
`docs/F9_SDD_KNOWLEDGE_INGESTION.md`, `ADR-0009`, and `ADR-0010`.

| Slice | Records |
| --- | --- |
| DTC descriptions, per code and qualifier | 93,521 |
| DID parameter definitions, all with units | 15,281 |
| DTC indexes and failure type bytes | 6,046 |
| On-demand self tests, stage 2, never available | 1,153 |
| Addressing | 161 |
| Platform addressing and networks | 3,056 |

Model-year resolution is implemented under `ADR-0011` as an opt-in derivation;
see `docs/research/sdd/MODEL_YEAR_BREAKPOINTS.md` for the reading it rests on,
which is corroborated rather than documented. Further breadth would come from
SDD components not yet surveyed, or from tester captures.


Turn SDD's diagnostic definitions into F5 `documented` evidence: module
inventories per platform, bus topology and addressing, identifier catalogues,
DTC definitions. Extend the F5 ingestion path from hand-placed fixtures to a
repeatable pipeline, since two artifacts do not exercise it meaningfully.

This is the highest-leverage phase in the project. Every stage-1 capability is
gated on knowledge rather than on Rust, and this is the only source that supplies
breadth. Provenance and classification are recorded per record; unknown stays
`UNKNOWN`.

#### F9 access path — how SDD data is actually obtained

Established 2026-09-01. SDD is **official JLR software**, not a grey-market
package: independent operators obtain it from JLR TOPIx at
`topix.jaguar.jlrext.com` under LINKS -> "SDD Manual Software Download".

**F9 needs only local installation and inspection** — the installer, its local
databases, EXML definition files, and configuration files. It needs no vehicle
connection, no programming, and no working J2534 driver. Diagnostic data is
deployed by installation, so the adapter never has to work for data to be read.

##### Resolved 2026-09-02: the installer download needs no subscription

The owner retrieved the full installer directly from JLR's own delivery host,
`diagnosticdelivery.jlrext.com/idscentral/SDD_169.00.001_FULL.exe`, without
purchasing anything. The two tiers are confirmed distinct:

- **installer download** — no subscription required;
- **vehicle connection and programming via official JLR services** — requires an
  active Diagnostic Programming subscription.

F9 needs only the first tier, so **F9 has no cost gate**. Artifact details,
hash, and the unsigned-distribution caveat are recorded in
`docs/research/sdd/PROVENANCE.md`.

Two access notes recorded so they are not rediscovered later:

- the CD bundled with a MongoosePro adapter is **not** a reliable SDD source. A
  CD holds about 700 MB while the current SDD download exceeds 2 GB, so a bundled
  disc is most likely the J2534 driver media, and any SDD on it would be a decade
  old. Do not buy an optical drive to chase it;
- the owner's hardware is an ASUS K56CB on Windows 10. Installing SDD there is a
  solvable prerequisites problem (.NET, database engine, compatibility shims) and
  is worth attacking once current media exists.

### F10 — multi-module read-only diagnostics (started 2026-09-02)

**Enumeration is implemented and golden-tested**; see
`docs/F10_MULTI_MODULE_DIAGNOSTICS.md`. `ADR-0012` decides how UDS read
execution reaches the application layer: a sibling `uds-execution` crate,
written and golden-tested offline on 2026-09-03. `ADR-0013` makes a module SDD
describes resolvable at all: family-level plans, per-module bus facts, and
adapter route bindings kept as evidence-backed knowledge rather than code.

**The composition root landed 2026-09-03 (`ADR-0014`).** The shell loads a
data library of exported manifests and surveys a vehicle: every module the
knowledge associates with it, reachable or not, with the resolver's reasons.
Run against the real corpus, an X250 MY2010 surveys as 39 modules, 28
reachable and 11 gatewayed ones named; an L405 MY2014 as 52 modules, none
reachable, each naming the unbound bus; an L322 MY2006 as 33 modules, none
reachable, split between the pending `normal_fixed` derivation and K-line.
See `docs/F10_MULTI_MODULE_DIAGNOSTICS.md`.

A listen-only capture landed the same day as the tester's zero-risk first
contact: it proves a live bus is on a J1962 pair and saves a `captured`
fixture, and it says plainly that it cannot name which bus.

`ADR-0015` then bound the 2014-and-later high-speed buses to `hs-can` as an
unverified research hypothesis and gave `mongoose-jlr` a live UDS read behind
the same prepared-transaction gate F8 uses for J1979. A tester's first
read-only request on such a car confirms or refutes the hypothesis; the
application shows it as a hypothesis until then. Fleet-wide, 617 modules are
reachable, 454 more await that confirmation, 360 wait on `normal_fixed`
identifier derivation and 274 on the medium-speed buses and sub-networks.

Remaining in F10, in order: the F13 intake that turns a tester's read report
into a `Captured` record; deriving `normal_fixed`
29-bit identifiers from the platform's prefixes and physical addresses with
ISO 15765-2 as `StandardDocumentation` evidence, which is what unlocks L322
MY04–MY07 and L319/L320 base over CAN; DID payload decoding from the
catalogue's encodings; joining decoded DTCs to the F9 descriptions; and
binding further buses, each with evidence. Describing the vehicle from a VIN
instead of typing SDD's programme and breakpoint marker is the deferred
"digital car" work.

**Bus coverage, decided 2026-09-03.** CAN first, K-line second, both in scope.

The SDD platform corpus classifies as 42 CAN-only programs, 0 K-line-only, and 3
mixed (L316 base, L322 MY06, L322 MY07). CAN therefore reaches every program;
K-line is needed only for the BMW-era body electronics of the early Range
Rover — DSM, HVAC, LCM, PAM, RCM and kin over DS2 on pin 7 — plus ABS and VIM
on the base L316. The MongoosePro JLR variant provides K-Line on pin 7 and
ROSCO on pin 8, verified from the user guide (`F2_JLR_NETWORK_INVENTORY.md`
addendum), so this is a software gap rather than a hardware limit.

Sequence: F10 completes multi-module diagnostics over CAN, which serves 93% of
programs fully and the powertrain and chassis of the other three; F14 adds
ISO9141/ISO14230 transport over pins 7/8 as its own phase with its own ADR,
because it is a new transport implementation and must not be debugged at the
same time as the first multi-module pipeline. Gatewayed sub-networks (MOST,
SUB_CAN1, NGI) stay stage 2 where gateway access is `ROUTINE_CONTROL` —
which is 28 of the 42 documents with a gateway; the MOST ring of the
L319, L320 and L322 of MY10 is reached by network address and became a
read-only route hypothesis on 2026-09-19 (`ADR-0039`, F25).

Whatever is unsupported is **shown**, never omitted: a module the application
cannot reach is listed with the reason, so a CAN-only build on an early Range
Rover states plainly which modules await K-line.

The first phase where the application addresses more than one ECU. Read-only UDS
services — `0x19` ReadDTCInformation and `0x22` ReadDataByIdentifier — plus
knowledge-driven module addressing and routing across buses. Extends F7's
prepared-transaction model from one target to many.

The architecture check must keep rejecting active and programming request
constructors. Read services only.

*2026-11-23, built (`FIXTURE_TESTED`, verified on the first tester's files):* the
platform document's `<fitment>` on every surveyed module — a silent optional
module drawn as SDD draws it, not as a fault (0 red on his last session, 11
before) — and its `<method type="connect">` on the modules SDD connects through
another before reading them (the VIM through the BCM): drawn as "not woken",
nothing sent. The configuration decoder reads an enumeration's options in place,
as SDD writes them, shifted only where a parameter's own options say so (110 bare
numbers on his configuration read, now 4; three values corrected). Next: a car
reads both — the tester's, on the next build he is given, or the owner's X250.

### F11 — application shell for real use (parallelisable with F9 and F10)

M1 done 2026-09-04; see `F11_TESTER_APPLICATION.md` for what is in and what
stays open.

The owner's explicit request: a finished desktop application rather than a test
harness. Module tree, DTC view with descriptions, live-data screens, session
flow, report screens, honest unsupported and error states, finished
presentation. The existing five components and 745-line stylesheet are a base,
not a rewrite.

Frontend work does not depend on F9's data landing, so it can proceed in
parallel — but it must not ship screens implying capability the knowledge base
does not have.

### F12 — signing and distribution (gated on `G2`)

Formerly F3.1, now critical path because it gates every tester. Strangers must
never be asked to bypass Windows security to run software that talks to their
car. The pipeline is committed and needs adapting to whichever CA the region
gate selects.

### F13 — tester programme (gated on F11 and F12)

*2026-09-09, ADR-0020:* the bench — a virtual vehicle answering on the adapter's own protocol from the loaded library — joins this phase, before the hand-out: it lowers the cost of deciding to take part to one installation, lets a tester walk the flow before the car, and gives CI an end-to-end test of the live path. It proves software only; VEHICLE_CONFIRMED still comes from cars. *Built the same day:* `IMPLEMENTED / FIXTURE_TESTED`, see `CURRENT_STATE.md`.

Tester-facing safety documentation and consent, a plain statement of what the
application does and does not do, report submission, and the intake path that
turns a returned report into F5 evidence. Testers operate their own vehicles at
their own discretion; the application must never imply otherwise.

*2026-11-14:* the first report with answers in it is in — the first tester's
L319 MY10 on build 1.2.8 (`CURRENT_STATE.md`) — and the intake ran on it the
same evening: 30 confirmations, 11 attempts, 2 bus observations, in a
manifest placed in the export set and in the re-issued copies of the owner
and the tester. The L319 MY10 survey shows 39 modules reachable and no
hypothesis: M2's mechanism has done its job once. What the intake does not
do yet (read a report inside the application, aggregate across reports) is
unchanged.

### F21 — the battery, read and shown as a standing indicator (2026-09-12, `ADR-0030`)

Built. A diagnostic session runs on the car's own battery and is exactly
when it is weakest, so the rail every read depends on is shown beside the
reads: a card in the session column with the state of charge, the voltage,
the current and the estimated temperature on its face, and the whole battery
monitor behind it — what the car leaks while parked, how the battery has
aged, what the car remembers about it, and, on a hybrid, the traction
battery from its own module. The knowledge is SDD's own: the platform
documents name these identifiers per module and per car, and the DID
formatting document describes the bytes of the ones this product can decode.
Nothing is judged, nothing is written, and no health percentage is computed
out of parts SDD did not put together.

Amended twice on 2026-09-19, on the owner's own car. A battery in SDD's own
low band — under 11.6 V, the edge its battery monitor's configuration
carries — is a precondition of the session, said in one line under the
header and inside the clear's confirmation. And because the X250's battery
monitor declares no voltage of its own, the voltage is the freshest of three
reads — the battery read's headline, the legislated `0x42`, a live supply
voltage — and stands on the cell of the key; the bench's rail follows the
scenario on all three.

*2026-11-15, amendment accepted and built (`FIXTURE_TESTED`):* the voltage at the connector, measured by
the adapter as SDD shows it — one `cGetValue`, value id 3, read from the
vendor library's `READ_VBATT` (`docs/evidence/MONGOOSE_VBATT_2026-11-15.md`)
— always on while the adapter is connected, first in freshness. The
tester asked for it; the record's own two unanalysed lines were why it was
missing. Next: the gate on the owner's bare adapter, then a tester's
session.

### F22 — what a module will accept, listed and not sent (2026-09-16, `ADR-0035`)

Built. Until now the product read SDD's module index for one half only: the
identifiers a module declares readable. The other half is knowledge too —
every identifier declared **writeable** or **controllable**, and every
**routine** a module declares it can run, each with the service that would
carry it, the session it requires, and the security level standing in front
of it where there is one. Over 1,790 documents that is 2,294 writeable
identifiers, 124 controllable and 8,144 routine entries over 253 distinct
numbers; 628 and 24 of them respectively sit behind security, and every
writeable and controllable one names the extended session. Each row carries
its safety class — `PERSISTENT_CHANGE`, `VOLATILE_CONTROL`,
`SERVICE_ROUTINE` — and the module panel lists them under what was read.

Nothing sends any of them, and this entry is not permission to. It closes
the four desk tasks the owner set on 2026-09-16 — rewrite the right side of
the reference, write the ADR, draw the operations into classes, try them on
the bench. The bench carries a module index of its own now, and a whole bench
session with the declarations on screen asked the vehicle for four services
only — `0x01`, `0x03`, `0x19`, `0x22` — and for none of the ten that stage 2
and stage 3 would need. The guard says the constructors are absent; the bench
says the vehicle was never asked. Both run on every commit.

### F23 — stage 2, step 1: the clear of the fault codes (built 2026-09-18, `ADR-0036`)

Built, on the branch `stage-2`, the day the owner authorised stage 2. The
first operation of this product that changes what a module holds, and the
mechanics every later operation of stage 2 reuses:

- **the service mode** — a switch for the session behind one consent, off
  on every start and every new session; while it is on the switch itself is
  red and so is the lamp in the corner (the bands the decision described were
  withdrawn the same day on the owner's word: two red bands made the screen
  absurd); the shell keeps its state and offers nothing of stage 2 while it
  is off;
- **the clear** — `0x14` for every group over UDS, DS2 `0x05` and KWP2000
  `0x14` on a serial line; offered under a module's fault codes only once
  they were read in this session, after one question that names the module,
  the operation, its class and what will be erased; tried in the default
  session and, where the module answers "not in this session", in the
  extended session opened for it and left after it; then the codes read
  again, so what returned at once is seen for what it is;
- **the record** — `dtc_clears`, schema `prowlone.dtc-clear`, class
  `SERVICE_ROUTINE`, with the read that found the codes and the read made
  after, the answer, the session and every exchange; `report-intake` takes
  the two reads as reads and the clear itself as nothing; the readable
  report gains "Service operations";
- **the guard** — the constructors `0x14`, DS2 `0x05` and KWP2000 `0x14`
  exist and are the only ones of their kind; the live path takes a service
  only as a prepared service of its class, through its own function, and
  the read function's body opens no session; `SecurityAccess`, the
  programming services and `EcuReset` stay forbidden everywhere;
- **the bench** — answers `0x10`, `0x14`, DS2 `0x05` and KWP2000 `0x14`,
  forgets a cleared module's codes for the rest of the session, and half its
  modules ask for the extended session first, so both paths run on every
  commit in the end-to-end test.

Judged illogical by the owner at the screen on 2026-09-18, reworked over
two days with his list, and accepted by him in the running window on
2026-09-19: «все тепер логічно».

The one collective confirmation, "clear the codes of all *n* modules", was
built the same day (`ADR-0036`, amendment of 2026-09-19): one question that
lists the modules, each asked in turn, each answer its own record. The step
is complete on the bench end to end, the K-line clear (DS2) included;
KWP2000's clear is proved at the crate level, the fixture having no KWP2000
module.
What outranks all of it is unchanged: no operation has met a car, and the
first write on one is the owner's, after a real read session has been
reported.

### F24 — stage 2, step 2: the on-demand self test (built 2026-09-19, `ADR-0036`)

Built the evening step 1 was released, on the amendment written before it.
The first routine this product runs, and the only one of this slice:
`0x0202`, the on-demand self test, where two records agree — the module's
index declares the routine without a security level, and the ODST pack
gives this car the test with its time and its timeout. Across the owner's
library that is 391 modules with screens in 20 programmes. In the service
mode, under the test in the module panel: one question with SDD's own
instructions in the help language, the class, the times and the
low-battery line; then the run, stepped by the interface one request at a
time — the extended session opened and held with a keep-alive, the request
for results once the data's time has run, the way back — and the module's
answer shown as the bytes it is, with the plain statement that this library
does not describe them; a stop gets through between two steps. Once the
run has ended the module's codes are read again, as after a clear, and
the codes that were not there before are listed as what the test found —
the way SDD's own screens say a self test works: the module runs its
monitors now and logs what it finds. The record `routine_runs` carries
every exchange and both reads; the readable report gains "Self tests
run". The guard was loosened for exactly this: one constructor, one
intent, one routine in a closed type. On the bench the whole-stack test
runs the test end to end on `SYNTHMOD` and finds the record.

Not in this slice: any other routine, several tests in one go, a meaning
for the result bytes, the self tests of K-line modules. No operation has
met a car.

**Widened 2026-11-28 (ADR-0036 amended, decision 11): the resets.** At the
L322 tester's question and on the owner's word, step 2 runs a second class
of routine: the ones whose name says the module forgets a learned value, a
counter or a record. A reviewed table in the ADR — twenty-four identifiers
with the names the data writes them under, the self test beside them — is
the closed set; a declaration is run only where the module's own index
declares the identifier under a name the table covers, because the corpus
shows an identifier alone names nothing (0x4013 is a gearbox adaptation
clear on a TCM and an oil-change reset on a PCM). VIN learn, keys,
immobilisation, programming, EEPROM, plant modes, configuration and every
routine that moves or primes stay out by name. A reset has no screen and no
time in the data: the extended session is opened, the start's answer is the
result, one request for results follows and its refusal ends nothing, the
codes are read again. Built and walked on the bench the same day; the table
is where the work returns to, one line at a time. No reset has met a car;
the L322 tester's TCM 0x4013 is the first asked for.

### F25 — the MOST modules by their own address (built 2026-09-19, `ADR-0039`)

The debt of the unreachable MOST ring, read again from the data: of the
42 platform documents with a gateway, 28 open it with a routine SDD's
data does not name, 7 are the NGI of 2016 and later, and 8 declare
`NETWORK_ADDRESSED` — the L319, L320 and L322, all behind the `ACM`. The
three MY10 documents address the ring's modules with plain 11-bit
identifiers at the medium-speed bus's own parameters, so the product
binds `SUB_MOST` to `ms-can` for L319 MY10–11, L320 MY10–11 and L322
MY10–12 as a built-in research hypothesis in `ADR-0015`'s form: nine or
ten more modules per car surveyed as reachable on a hypothesis, read on
the path the medium-speed modules already use, confirmed per vehicle by
the first answered read. The five older documents address the ring with
a 29-bit `enhanced` layout the data does not compose; their numbers are
recorded verbatim and the modules stay out, saying why. Every gatewayed
module now carries its gateway from the data, and the map says from it
why a sub-network waits. The bench reads a module behind a synthetic
gateway end to end. Decision 6, the same night: the MY10 documents give
those MOST modules only a physical address, so the request is read from
it and the response derived eight above (1,528 of 1,528 declared pairs
in the corpus), `Unverified`, on the exporter's request; the library is
re-exported for it.

Not in this slice: a routine to any gateway (the X250's ring included:
its evidence path is a capture of a genuine SDD session, or the owner's
decision on SDD's program binaries), the `enhanced` layout, NGI.

*2026-11-14, on the first tester's L319 MY10:* four of the nine MOST
modules the hypothesis put on `ms-can` answered the fault-code read by
their own address — AAM (with a fault code), APIM, FEM, TEL — so the
hypothesis is `VEHICLE_CONFIRMED` for this programme-year for those four,
as the record said it would be, by the first answered read. The five
silent ones (DABM, DACMC, REM, SRM, TVM) are equipment a car has or has
not; they stay a hypothesis, refuted by nothing.

### F26 — the parameter and state names in SDD's Russian (built 2026-10-03, `ADR-0034` amended)

The one data layer still English only — the names of identifiers,
parameters and decoded states — now comes in SDD's own Russian beside the
English, from SDD's Russian pack, `COMMON_SDD_DATA_SNAPSHOT_LANG_RU`.
Because the English name is the parameter's own claim key, the Russian
joins by structure, not by text: the same `KeyedData` and `ReadParameter`
ids, the same converters and state ranges. Shown under the switch the help
follows — our own wording first, SDD's Russian, then SDD's English — with
no new control. The library doubled its DID catalogue (30,562 records) and
was re-issued (`2AFF-199F`, 533,208 records). Fixture-tested from the golden
to the bench.

Later the same day the passport, mileage and battery rows followed: the
mileage from the catalogue's twins; the battery through a twin the platform
adapter writes from the Russian name the exporter joins to the formatting
row by structure, the platform document having no Russian of its own; the
passport with none to show, since SDD names the identification identifiers
in the platform document alone, in English. Re-issued `0807-B35C`,
533,775 records.

Not in this slice: the browser demo; any language other than English and
Russian for this layer.

### F14 — K-line transport for the legacy buses (brought forward 2026-09-12, `ADR-0029`)

ISO 9141 / ISO 14230 over J1962 pins 7 and 8, which the MongoosePro JLR variant
provides as K-Line and ROSCO. Needed only for the BMW-era body electronics of
L322 MY06–MY07 over `DS2` and `DS2_PIN7`, its diesel PCM and TCCM over
KWP2000\*, and for ABS and VIM on the base L316 over KWP2000 and ROSCO; every
other programme is fully served over CAN. The plan had it after M6 so that a
new transport would not be debugged alongside the first multi-module
pipeline; the owner weighed that against having the code ready for the first
such car and chose to build now and correct on the car — a decision on order,
his to take, recorded in `ADR-0029`.

**Slice A — built 2026-09-12.** The platform ingest reads the `<iso>` buses
(baud, byte framing, wake-up, the stated pin) and each module's one-byte node
address; a hypothesis manifest binds the six bus names to the adapter routes
`k-line-7` and `k-line-8`; two crates, `ds2` and `kwp2000`, hold the framing
and the read-only requests — identification and fault memory, the link
handshake, `ReadEcuIdentification`, `ReadDTCByStatus` — with the clear-fault
services and every write absent and the architecture check enforcing it; the
resolver asks for no CAN identifier format under a serial node addressing;
the survey shows every such module with its bus, pin, baud, protocol and node
address, as a hypothesis where the protocol is spoken and with the reason
where it is only named (KWP2000\*, ROSCO). No request travels on a K-line
yet: the routes refuse every open.

**Slice B — next.** A `kline-execution` crate preparing a K-line transaction
from the resolver's plan; the Mongoose device opening resource 3 or 4,
selecting the pin, waking the bus as the bus says, sending and reading; the
pin-select word, the wake-up and the outbound record as hypotheses tried by
`scripts/mongoose-probe/mongoose_kline_probe.py` against the adapter alone,
no car needed; the shell reading a K-line module through the same record and
intake as a CAN one; the bench answering DS2 and KWP2000. Until the probe has
run, the path stays `IMPLEMENTED / UNVERIFIED` and the shell says so.

### F15 — live reading: the same reads, repeated (decided 2026-09-10, `ADR-0022`)

The owner asked for visualisation — gauges, the car seen from above, cards
for fault codes — and the library was read for what it holds before
answering: four of his six blocks are served, per module, by 15,281
identifier parameters; restraints and the traction battery are not served
at all. `ADR-0022` decides the operation: `LIVE_READ`, class `READ_ONLY`, a
loop of the reads the product already makes, in the default session, one
request in flight, at most sixteen pairs, a floor of 100 ms between
requests, a ten-minute cap, a stop that gets through between any two
requests, every sample recorded in the report with the marks a single read
carries. The cadence is measured before any gauge is drawn. Standard J1979
mode 01 and 02 follow as their own slice. Order: the ADR, the cadence on
the bench, the service with a plain table, then the visual layer — and the
first real tester report outranks the last two, because they build over a
read path that has never met a vehicle. The owner names this the start of
the 1.1 line. *Measured 2026-09-10:* the link costs ~16 ms a round trip, the
software 0.01 ms, so the cadence is the link and the module. *Decision 7
built the same day:* the legislated services, codec to screen, on the
standard's own addressing, `IMPLEMENTED / FIXTURE_TESTED`. *Decision 9(c)
built the same day:* `LiveReadService` and the plain table — the set from
the library, the floor and the cap enforced in the shell, the samples
recorded whole, `IMPLEMENTED / FIXTURE_TESTED`. What remains of F15 is the
visual layer, and the first real tester report still outranks it.
*Visual layer built 2026-09-17* — the owner's research and his word over a
first attempt that drew a row of gauges: not dials for everything, but what
workshop tools do. The table is the one list; a row is marked for a tile or
for the one chart, where every marked parameter is drawn to its own span
over the same axis of time; rows at zero are hidden until asked. SDD records
no normal range for any parameter, so the only limits are the operator's,
set on a tile and kept on the machine, and nothing colours itself against
anything else. Over the table, on one button, the instrument panel after the
car's own cluster: the speedometer, the tachometer, and between them what
crossed a limit or, while nothing has, the key readings. Units are shown as
symbols in the interface language (`В`, `км/год`, `об/хв`; SDD's `int` shows
nothing) and a reading carries the decimals of its converter's step. The
bench writes a reading a car could show through the parameter's own
converter (`ADR-0020`, amendment of 2026-09-17). `IMPLEMENTED /
FIXTURE_TESTED`; `ADR-0022`, amendment of 2026-09-17. Nothing of F15 is
open. What outranks it is unchanged: the first real tester report.

*2026-11-23, built (`FIXTURE_TESTED`, `ADR-0044`):* SDD's generic identifiers —
the catalogue's 1,140 entries qualified to no module and no car, where every
signal of his SDD's engine datalogger comes from — are offered under every module
of the live read as SDD offers them: behind a fold with a filter, ticked as the
module's own are, marked, declined by the module at read time. No grouping by
system: it is not in the data. Next: a car; and, if a tester wants the engine's
list in one place, the question of a grouping is his to raise.

### F16 — the odometer, read from every module (decided 2026-09-11, `ADR-0024`)

A car keeps its mileage in dozens of places, and a rolled-back car is rolled
back only where the tool could reach. The catalogue was read before this was
decided: SDD declares `0xDD01` **Total distance** for **92 module families**
over 21 programmes, the cluster's own `0x61BB` beside it, and — sharper still
— odometer stamps inside event histories: a gearbox stall, a failed gear
selection, a delayed park engagement, the Jaguar flight recorder. An incident
recorded at a mileage the car has not reached is not an ambiguous signal.

`ADR-0024` decides the operation: `MILEAGE_SURVEY`, class `READ_ONLY`, every
reachable module asked once, a table of module, identifier, reading and the
difference from the highest reading on the car, with event stamps shown apart
and compared to it. No verdict is ever printed — a number in a column is the
whole of what is claimed, a module that stayed silent is silent and not a
zero, and the legislated "distance since the lamp came on" is excluded by
name so it can never be mistaken for an odometer. Nothing is written, in this
stage or any other: correcting an odometer is the fraud the feature exists to
expose.

It is the network check with one identifier instead of fault codes, so it
needs no new crate and no new safety class. It is also the first capability
that serves someone who does not own the car yet — which reaches further than
the tester programme has so far.

### F17 — the numbers say their names in the user's language (decided 2026-09-11, `ADR-0025`)

Every reading arrives with a name from SDD's catalogue, in English: 15,281
parameter definitions under 4,977 distinct names, shown raw in all three
interfaces. Two translations turned out to exist and the choice had to be
measured rather than assumed.

SDD publishes its whole catalogue in twelve languages, Russian among them and
Ukrainian not — 15,269 keys in the Russian component against 15,269 in the
English, nothing left in English, no name with two renderings. The owner
translated all 4,977 names himself, into Russian **and** Ukrainian, and his
file won on the numbers: exact coverage including SDD's double spaces, `bank`
rendered one way in 254 names against JLR's 249 `блок` and 5 `ряд`, a mean
name 69.8 characters against 78.3 for a column that shares its row with a
value, and `Total distance` reading `Общий пробег` where JLR reads `Общее
расстояние` — wrong for an odometer, and the very parameter F16 asks every
module for.

`ADR-0025` decides what it is: a dictionary, not knowledge. It never enters
the knowledge store, carries no evidence and no validation state, and can
never move what the product believes about a car, because it says how a
phrase reads and nothing about any vehicle. It lives in the repository beside
`dtc_standard_text.tsv` — the owner's own work, not JLR's text — and the
English stays the identity: the report keeps it whatever the interface
language, because evidence does not change language. A name with no row shows
its English, one name at a time.

Ukrainian becomes a full interface for vehicle data for the first time.

### F18 — the fault-code help is SDD's own text, in English or Russian (`ADR-0034`, 2026-09-13; supersedes `ADR-0026`)

**Withdrawn on 2026-09-13.** The owner's decision: no translation of the help,
by anyone, ever. SDD ships the layer in Russian in the same installer — the
same 6,171 documents, the same names, only the words changed — and that is
what a Russian or Ukrainian reader is shown, with English one switch away;
the 27,493 rows of our own wording left the product with the module that
read them. What follows is the record of the decision this one replaced.

The help a code got — possible causes, actions required, the conditions the
module sets it under — was SDD's English in all three interfaces. The owner
wrote all 26,893 named texts in three languages, in two rounds measured
against the source each time; two faults were corrected here and logged line
by line. The words are this project's own; the library still decides which
lines a car is given.

`ADR-0026` decides where it lives and how a line finds its row: in the
repository beside the parameter names, keyed first by the mnemonic's name and
then by a fingerprint of the line, never by the line itself. The first build
reached 88 % of what a screen shows because the library split named texts on
the newlines inside them; the 2026-09-12 amendment has the ingest name a
screen's items, so a library exported from that day reaches every line the
owner wrote. Ukrainian has this layer for the first time in any tool.

What remained — 13,130 sentences — is what could be neither written by hand
in any reasonable time nor trusted to a machine, which is why the decision
above replaced this one.

### F19 — the module passport (decided and built 2026-09-12, `ADR-0027`)

The first row the owner took from `CAPABILITY_MATRIX.md` to finish stage 1:
the part numbers fitted, the serial, the software and hardware levels a
module holds, read as one operation instead of one identifier at a time by
someone who knows the numbers. The platform documents were read first: every
one names, per module, the identifier sets `NET`, `SWDL` and `PDI` — 3,168
set definitions, 549 distinct identifiers, 5,671 references over 55
documents — and every `NET` set opens with the same block SDD comments as
*Core PIDs*: `0xF111` core assembly, `0xF112` assembly, `0xF113` delivery
assembly, `0xF18C` serial, `0xF188` software, `0xF191` hardware, `0xF190`
VIN, `0xF103` active network configuration.

`ADR-0027` decides that the passport is SDD's own list for that module on
that car, recorded in the DID catalogue's shape with the encoding
`text=ascii`, so a passport read *is* a module read through the same
prepared transaction, the same record and the same intake; that a value is
the text it is — printable ASCII with the padding trimmed, bytes with the
reason otherwise, nothing parsed and nothing compared; that the operation is
`MODULE_PASSPORT`, class `READ_ONLY`, in the mileage survey's shape; and that
the label on screen is this project's own, keyed by the identifier, with
SDD's name beneath as the row's identity. *Built the same day:* the ingest
slice (34,788 records over 99 module families and 21 programmes; the library
re-exported to 314,462 records and the owner's copy re-stamped), the decoder,
the bench's part-number-shaped answers, the service, the panel and the button
beside the mileage one, the session bundle's `module_passports`, the intake's
`module_passports[i].reads[j]`. `IMPLEMENTED / FIXTURE_TESTED`; no build, the
owner batches the work. Not decided: whether a software level is current —
SDD's `IVS` part lineage could say, and comparing is a separate ADR.

### F20 — the car configuration file, read as SDD reads it (decided and built 2026-09-12, `ADR-0028`)

The second row the owner took from `CAPABILITY_MATRIX.md`: "CCF read" had
been in stage 1's own definition since 2026-09-01 without a line of code.
The corpus was read first. SDD describes one car's configuration in a
`CCF_DATA_<PROGRAM>[_<YEAR>].xml` — 46 documents, 22 programmes, `MY04_5`
to `MY17`: the module keeping the master copy (`GWM` 19, `BCM` 14, `IPC` 7,
`RSJB` 6) and the modules holding copies; blocks (`CCF`, `EUCD`, `ITP`,
`VEH_BUILD`, `MCODE`, `RES`) each read with `0x22` from one identifier at an
offset and a length — `0xF106` for 196 bytes on the X250 of 2010, `0xF105`
carrying two blocks at two offsets; and a layout of 22,185 groups, 38,576
parameters (`ENUM` 24,420, `BOOL` 10,231, `BIN` 1,941, `ASCII` 1,790, `BCD`
162) and 142,162 options, of which SDD's own editor displays 2,708. Two
schemes: 28 documents address every block plainly; 18 — the gateway cars
from 2014 on — page the `CCF` block through VDF blocks over `0xEE00`, a
mechanism the corpus describes but whose request sequence this reading does
not establish.

`ADR-0028` decides: read as SDD reads, sync module first and then each copy,
one `ReadDataByIdentifier` per module and identifier, the block sliced at
its offset; record the identifiers in the catalogue's shape (`ccf=<BLOCK>;
offset;length`) so the read is a module read, and the layout as its own
entity kind, `ConfigurationParameter`, one record per parameter with its
texts resolved in English and Russian at ingest; decode every value as the
type SDD declares and never judge it; compare copies with the master and
show both; record nothing that leads to a write — `serviceIdWr`, the VBF
names and the memory-read sources are left where they lie; refuse a paged
car with the reason. *Built the same day:* the ingest slice, the exporter's
`ccf.json` with the whole text database read for the titles, the library
re-exported, the decoder, the bench's plausible blocks, `CcfService`, the
panel with SDD's rows behind one switch, the session bundle's `ccf_reads`,
the intake's `ccf_reads[i].reads[j]`. `IMPLEMENTED / FIXTURE_TESTED`; no
build, the owner batches the work. Not decided: describing the vehicle from
its configuration (SDD's `qualifier_map` — the "digital car"), the VDF read.
*Decided later the same day:* the configuration's texts become this
project's own in both languages, the way the names and the help were —
our own words as the goal, a technical phrase that has one natural form
kept as it is — 2,782 distinct texts, `prowlone-ccf-texts.csv` on the
owner's desk. How those texts get their words is **not decided**: the
local run was thrown away on 2026-09-12 (`CURRENT_STATE.md`) and nothing
replaced it. See `ADR-0028`.

### Beyond stage 1

Service functions and configuration follow only after an explicit owner decision
and the ADRs described under "Scope". Not scheduled here yet.

The desk work of stage 2 began on 2026-09-16 by the owner's decision, while no
tester's report exists: `ADR-0035` and F22 put the catalogue's other half into
the knowledge base and drew every operation into its safety class, listing them
and sending none. That was preparation, not authorisation. The authorisation
came on 2026-09-18 with `ADR-0036`: stage 2 proceeds in four steps — clear
the codes, run a routine, drive an actuator, change an adaptation — each with
its own confirmation in the interface and the architecture guard loosened
visibly, in the same commit that adds the operation. Stage 3 stays declared
direction only.

`CAPABILITY_MATRIX.md` (2026-09-12) lists, row by row, what SDD 169 does at
its fullest — read from its own scripts and module documents — against what
ProwlOne does today, what stages 2 and 3 would add, what is technically
reachable, and what is excluded for good. It is the list to plan those
stages from; it decides nothing by itself.

## Currently prohibited

Under `SAFETY_BOUNDARIES.md` and `ADR-0005`, unchanged by the staged scope above:
ECU firmware flashing, VBF programming, bootloader or recovery flashing, key,
immobilizer, or security programming, arbitrary EEPROM writes, any public
arbitrary CAN transmit API, and use of X250 diagnostic connector pins 12/13.

Stage 2 is authorised by `ADR-0036` (2026-09-18) and proceeds one operation
class at a time, each visible in the guard and in `SAFETY_BOUNDARIES.md`;
what stands behind JLR's security level stays unavailable inside it. Stage 3
is declared future direction, not authorisation: any move into it requires its
own ADR — and for firmware programming, an ADR that explicitly supersedes
`ADR-0005`. Silent scope expansion is the specific failure mode these
documents exist to prevent.
