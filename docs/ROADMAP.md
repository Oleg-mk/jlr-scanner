# Roadmap

**What is ahead, and why in that order.** Where the product is now is in
`CURRENT_STATE.md`; what was done, day by day, is in `docs/journal/`. All
three are store of record. None may live only in a chat session, an issue
tracker, or an assistant's context window.

## How this file is kept

- It stays under 200 lines and holds only what is ahead and the decisions
  that bind it. An item that is done leaves the queue: its account is an
  entry in the journal, its state a row of `CURRENT_STATE.md`.
- The order of the queue is the owner's. An item is added, moved or
  dropped on his word, and the day's journal entry says so.
- Until 2026-12-05 this file also carried the history of every phase. That
  text is in `docs/journal/roadmap-to-2026-12-05.md`, word for word. Where
  another document cites `ROADMAP.md` with a phase (F9 to F26), a milestone
  (M1 to M6), a gate's paragraph or a status by date, it means that file.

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

## Standing decisions

Each was taken by the owner and is closed: it is not re-proposed, and it is
changed only by his word. The reasoning is where the last column says.

| Decision | Since | Where the reasoning is |
| --- | --- | --- |
| Validation is a community tester programme. The owner's X250 is not a test vehicle (`G1`). | 2026-09-01 | `CLAUDE.md`; the gates in the earlier roadmap |
| The adapter class is J2534 / MongoosePro JLR. ELM327-class devices are not supported; ease of use of the adapter is a first-class requirement (`G3`). | 2026-09-01 | the same |
| SDD's own diagnostic data is the breadth driver, tester captures are the validation layer, public sources are supplementary and never promoted. SDD is never a runtime dependency, a bundled asset or a redistribution. | 2026-09-01 | "Knowledge sources" in the earlier roadmap; `ADR-0004`, `ADR-0009` |
| The library goes to named testers only, apart from the installer; every copy is stamped, signed and expiring (`G4`). | 2026-09-03 | `ADR-0019` |
| Testers run the unsigned build CI makes; the guide names the prompt they will see. The signing identity is decided (`G2`), the certificate is set aside. | 2026-09-05, 2026-09-09 | `F3_1_WINDOWS_SIGNING.md` |
| The product says plainly what it does not do yet and what it will never do. | 2026-09-05 | "Positioning" in the earlier roadmap |
| Versions are `1.<stage>.<build>`. | 2026-09-17 | "Version numbers" in the earlier roadmap |
| Stage 2 proceeds one operation class at a time, behind a service mode switched on per session and one confirmation per operation. | 2026-09-18 | `ADR-0036`, `SAFETY_BOUNDARIES.md` |
| 1.2.x is the testers' line; a write to the car is at the tester's own risk, and the application says so. | 2026-10-12 | `ADR-0036`, decision 8 as amended |
| Every build is published on the Releases page as a pre-release, the library never with it — as soon as CI has built it and its sizes and SHA-256 are in the release's journal entry, without asking again. The release itself, the version bump, waits for the owner's word. | 2026-10-12, 2026-11-15 | "Version numbers" in the earlier roadmap |
| Reading on the move is allowed with a passenger at the laptop. | 2026-11-28 | `ADR-0022` |
| A car proves a way or a function, once, for every model that goes by it. Nothing is planned, withheld or said to a user model by model. | 2026-12-06, 2026-12-19 | `CURRENT_STATE.md`, "What has answered, by way" |
| A build is made when a tester's file has brought something or a stage is done, and not otherwise. | 2026-12-19 | the journal of that day |
| A mending carries one test that failed before it, and rare cases are not hunted: what follows the mendings is a real car, not more tests. | 2026-12-25 | the journal of that day |
| Two applications over one core: ProwlOne, the laboratory where every function is earned, and ProwlOne DX, in its Personal and Professional editions, for the car's owner, which takes only what ProwlOne has established; ProwlOne Cloud, the shared library. One repository, one core, never a fork. | 2026-12-06, 2026-12-09 | `ADR-0047` |
| This project creates no account, buys no certificate and connects to no vehicle on the owner's behalf. | from the start | `CLAUDE.md` |

## Next, in order

The line the owner accepted on 2026-12-19: reading proved on cars makes DX
Personal; SDD's procedures whole make DX Professional; the server follows when
DX has read a real car. Each stage is agreed with him when it comes. A stage
starts when its condition is met, not before; one whose condition is someone
else's — a tester's file, the owner's word — is waited for, not worked around.

| # | Work | Starts when | Why here |
| --- | --- | --- | --- |
| 1 | **The cars: one short task for each tester**, each made of what has not answered yet. The F-Type: the modules behind its gateway, one self test with his own scan tool as witness. Any car at hand: the passports, the battery with the ignition on, the mileage. The XE of 2016: its configuration in one answer. The Discovery 3 of 2009: 29-bit addresses. The L322 of 2012: a session behind a Mac. | Build 1.2.28 and its copies of the library are in their hands. | Each is one look for every model that goes by it, and none needs a line of code. One task and one reinstall to a tester (the owner's rule, 2026-11-15). |
| 2 | **SDD's procedures whole**: an item of its menu with every step and every screen — the seat with its calibration, the gearbox with its drive. First shown, then run; after them SDD's own programs, one at a time. Each write its own amendment to `ADR-0036`. | To show: the owner's word. To run: a routine has answered on a car. | Counted on SDD's menus, a fifth of what they offer is whole procedures without security and more than a third is SDD's own programs. |
| 3 | Step 3 of stage 2: the actuators (`0x2F`, `VOLATILE_CONTROL`). | A self test has run on a car once; the amendment to `ADR-0036` is written before the code. | One operation class at a time: not a third class of write before the second has met a car. |
| 4 | **ProwlOne DX as an application** over the common core, on the bench first (`ADR-0049`). Begun 2026-12-20: it meets, names and checks the car and shows three pages; the mileage, the battery, the configuration, the live data and the history came 2026-12-21, the tests and service 2026-12-22 (the owner moved it before a procedure's first run on a car): all nine pages. Next one connection to any car. The procedures of maintenance - a new battery, an oil change, the service interval - stay on «Тести та сервіс», which opens with a section «Після обслуговування» of buttons in the owner's words, each the procedure SDD has for that car or saying why there is none; no page of their own (the owner, 2026-12-21: «підтримую твоє бачення»). | Met: the F-Type was read whole on 2026-12-20. The owner's word for each stage. | It takes only what ProwlOne has established (`ADR-0047`). |
| 5 | **The server**, version 2.2.1: the shared library issued without a hand (`ADR-0019`). | DX has read a first real car. | Until then every copy is cut and stamped by hand, for four people. |
| 6 | **The decision on the module's security access.** A third of what SDD's service menu offers stands behind it. | The owner's own decision, a lawyer asked first. | No work here leads to it by itself: this product opens no module's security. |

## Set aside, and what would reopen it

| What | Where it stands | Reopened by |
| --- | --- | --- |
| A signed installer | The pipeline is written; the certificate is not being sought. | The owner, once results justify the certificate. |
| A service that issues libraries | Not built; every copy is cut and stamped by hand (`ADR-0019`, amended 2026-10-12). | Stage 5 above, or real demand from testers before it. |
| K-line on a car (`ADR-0029`) | Built; no K-line module has answered. | The first early L322 or L316 among the testers. |
| The buses of the older Jaguars, SCP and NVJCOM | Not in the plan; the protocols are not written. | An owner's decision. |
| The protection of a clear and a routine against a car changed in a short break of the link | Three days' work, 2026-12-23 to 25, kept apart from the branch: far more code than the danger is worth. What is open is in `CURRENT_STATE.md`, "Open", 7. | The owner, before ProwlOne DX goes to a tester: then the smallest change to each, with a test each. |
| Step 4 of stage 2, the adaptations | Not started: the named procedures are knowledge the library does not hold. | That knowledge, then its amendment to `ADR-0036`. |
| Waking a module through another (`VIM_CONNECT_01`) | Not built: SDD opens another module's security for it (2026-12-19), and this product opens none. | An owner's decision on security access, with an ADR of its own. |
| Correcting SDD's data where a car has shown it wrong | Not decided; the mileage survey works around one case (`ADR-0024`, decision 10). | An ADR for the knowledge base. |
| Stage 3: configuration | Declared direction only. | Its own ADR; for firmware, one that supersedes `ADR-0005`. |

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
