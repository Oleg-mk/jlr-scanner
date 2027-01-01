# CLAUDE.md

Independent diagnostic application for Jaguar / Land Rover / Range Rover of the
SDD era. Rust core, Tauri 2 shell, one adaptive React UI, MongoosePro JLR adapter.

**This product replaces SDD; it is not a scanner.** A cheap OBD-II dongle plus a
phone already covers generic scanning, so that is not the goal. The goal is the
capability SDD has and a scanner cannot reach — every module on every bus,
manufacturer-specific diagnostics, JLR knowledge — without SDD's Windows 7,
virtual-machine, and install misery. Good hardware, modern stack. Current scope
is stage 1: full read-only diagnostics. See `docs/ROADMAP.md`.

## Start here

The repository is the store of record, not any chat session. Resume work by
reading, in this order:

1. `docs/CURRENT_STATE.md` — where the project is: one table of functions
   against their honest validation states, and what is waited for. Under 200
   lines; read it whole.
2. `docs/CAPABILITY_MATRIX.md` — the measure of the product: every function of
   SDD's, and how much of it is here. Work is chosen, planned and reported to
   the owner by its rows, never by cars; a car is only an example on a screen
   (his words of 2026-12-26: «знову тіж граблі», then «Так, від SDD»). Read its
   head and the section your work touches, and change the row together with the
   work. `docs/BEYOND_SDD.md` is its other half: what SDD does there and what is
   added here, kept on his word of 2026-12-29 for us and for users; what adds
   something writes its line there.
3. `docs/journal/` — what happened and why, by month, newest first. Read the
   newest entries of the current month, and an older entry when a document
   cites its date; never the whole folder.
4. `docs/ROADMAP.md` — what is ahead: the owner's standing decisions, the queue
   of work in his order with what each item waits for, and what is set aside.
   Under 200 lines; an item that is done leaves it for the journal.
5. The relevant `docs/F*.md` phase document; and `docs/DX_LOOK.md` before a page of
   ProwlOne DX is added or restyled: every rule of its look, in one place.
6. `docs/adr/` — why each architectural decision was taken.

Never ask the owner to re-explain state that these documents already hold. If you
learn something that matters tomorrow, write it into them today: the day's
account as an entry at the top of the month's file in `docs/journal/`, and a
state that changed in its row of `CURRENT_STATE.md`. That file is edited in
place and is never a journal again: by 2026-12-05 it had grown to 317 KB, more
than a session could read, and the entries were moved out of it that day.

## The invariant

> **JLR KNOWLEDGE != PROTOCOL != TRANSPORT != UI**

This is machine-enforced by `scripts/check-architecture.mjs`, which fails on
vehicle-program hardcoding in protocol code, knowledge depending on transport or
protocol, a public application CAN TX API, active or programming UDS request
constructors, and new frontend access to execution crates. Read
`docs/ARCHITECTURE.md` before touching crate boundaries.

## Commands

**Before pushing, run this and nothing less.** It is everything CI runs, in
one command: the architecture boundaries, the frontend lint, tests and build,
then Rust `fmt`, `clippy` and the tests for the portable crates and for the
Tauri shell, both in Docker.

```powershell
powershell -File scripts/preflight.ps1
```

It exists because on 2026-09-09 two pushes failed CI on `cargo fmt --check`,
a step that was in the CI job and in none of the local checks — the local
checks being whatever anyone remembered to type. Add a step to CI, add it
here. `-SkipShell` leaves out the slow Tauri crate; use it only for a change
that cannot reach the shell.

The Rust steps check a fresh clone of the commit, its lines ended as a
Windows checkout ends them, and not the working folder: on 2026-12-19 a
release tag went red on a test that read a fixture line by line and was
green in the folder. So commit first. `-WorkingTree` checks the folder as it
stands, for a look before committing, and writes no mark; neither does a
run made while the folder holds changes the commit has not got.

The push itself waits for it. A full run that passes writes the commit it
passed on to `.git/prowlone-preflight-ok`, and the pre-push hook refuses a
push of any other commit — installed once per clone with
`powershell -File scripts/install-hooks.ps1`. It exists because on
2026-11-08 a release was pushed with Docker down and the Rust steps red:
the push had been chained to the preflight by hand, and the hand did not
look. Never chain `git push` after the preflight with `;`.

The pieces, when one of them is all you need:

```bash
node scripts/check-architecture.mjs
```

```bash
pnpm lint
```

```bash
pnpm test
```

The `pnpm` scripts filter the frontend **by path**, not by package name: the
name filter matched nothing after the product was renamed and passed anyway,
so three builds shipped with the interface unchecked. Do not put a package
name back into those filters.

Rust tests run cross-platform except for two crates. Smart App Control on the
Windows host blocks freshly linked unsigned test binaries with error `4551`, so
prefer running the portable majority under WSL2 or Linux:

```bash
cargo test --workspace --exclude prowlone-shell --exclude prowlone-dx-shell --exclude app-core --exclude transport-serial
```

That covers every F4–F8 golden test, including the F8 transport-fake Mongoose
exchange. Only `transport-serial` and `prowlone-shell` genuinely require
Windows; `app-core`, the application core that holds the serial transport
(`ADR-0047`), is tested with the shell, by `scripts/preflight-shell.sh`, and so
is what of that transport does not need Windows. See
`docs/F3_1_WINDOWS_SIGNING.md` for the Smart App Control details.

The types the interface shares with the shell are declared once, in
`crates/app-contracts`, and the frontend's copy is generated (`ADR-0045`).
After changing a contract type, write the file anew - for both windows at once -
and commit it with the change; `cargo test` fails until you do, and never write such a type by hand
in the frontend:

```bash
cargo test -p app-contracts write_the_interfaces_contract_types -- --ignored
```

There are two applications in the repository (`ADR-0047`): ProwlOne in
`apps/scanner` and ProwlOne DX in `apps/dx`, over one core. Since 2026-12-26
ProwlOne DX is the main one: the testers', and the first to show what is new;
ProwlOne is the workshop. The Tauri tool run from the root finds ProwlOne; DX is
built by name:

```bash
node scripts/dx.mjs build --no-bundle
```

## Working discipline

Taken from `docs/DEVELOPMENT_PRINCIPLES.md`; these are not style preferences.

- Work in this order: agree with the owner in conversation, build, verify,
  then write a short record of what was done and proved. Never change the
  architecture silently: the owner's agreement in conversation is the
  permission, and the record (an ADR for an architectural change, a journal
  entry for the rest) follows the work, not the other way round. An old
  record that stands in the goal's way is changed together with the work,
  not presented to the owner as an obstacle. The one exception is a new
  operation that writes to a car (see Safety boundaries below): its
  amendment, its row and its guard rule come in the commit that adds it.
- Unknown stays `UNKNOWN`. Never let an assumption become a recorded fact, and
  never generalize vehicle knowledge speculatively.
- Validation states are independent and not interchangeable: `IMPLEMENTED`,
  `FIXTURE_TESTED`, `HARDWARE_CONFIRMED`, `VEHICLE_CONFIRMED`. Report exactly the
  one that was earned.
- Synthetic fixtures prove protocol behavior only. They must never be presented
  as JLR evidence, and they cannot be promoted to real evidence.
- Every physical milestone gets a reproducible fixture or test.
- Fail closed. Unknown or unvalidated procedures are unavailable, not guessed.
- The public tree says that the library is derived from SDD's own data, and
  never how that data was obtained: no local corpus folder names, no account
  of the owner's own tooling. `scripts/check-architecture.mjs` fails on the
  known patterns. The owner's own guide is kept outside the repository.

## Safety boundaries

Every diagnostic operation carries exactly one safety class; see
`docs/SAFETY_BOUNDARIES.md`. Stage 1 is `READ_ONLY` throughout. Stage 2 was
authorised on 2026-09-18 (`ADR-0036`) and proceeds one operation class at a
time behind a per-session service mode; its first operation, the clear of a
module's fault codes, is `SERVICE_ROUTINE`.

Never add: a public `send_raw` / `send_can` / `send_bytes` / `send_payload` or
any arbitrary CAN transmit API; ECU firmware, VBF, bootloader, or recovery
flashing; key, immobilizer, or security programming; arbitrary EEPROM writes;
or use of X250 diagnostic connector pins 12/13.

The first write operation in the product is the DTC clear of `ADR-0036`
(stage 2, step 1, 2026-09-18): its own ADR, the class `SERVICE_ROUTINE`, the
service mode's consent and one confirmation per operation, the architecture
guard loosened for exactly that service in the commit that added it. Every
later operation of stage 2 follows the same path — an amendment to that ADR,
its row in `SAFETY_BOUNDARIES.md`, its guard rule — and none is folded into
a read.

## Validation strategy and owner-only gates

Validation is a **community tester programme**, not owner-vehicle testing. On
2026-09-01 the owner declined using his own X250: the car is in daily use and
operationally critical, and recovering a disabled vehicle costs more than
replacing it. That decision is closed — do not re-propose it.

Consequences worth knowing before planning any work:

- code signing is an improvement, not a gate. On 2026-09-05 the owner decided
  that the tester programme runs on the unsigned CI build: the testers are
  people who already run SDD on machines of their own, `docs/TESTER_GUIDE.md` states
  exactly which Windows prompt to expect and what it means, and a working
  application matters more than a signature. The signed installer (M4) follows
  once real results justify the certificate;
- knowledge, not Rust, is the binding constraint: the base holds about 5 KB of
  real evidence, so SDD's own diagnostic data is the breadth driver and tester
  captures are the validation layer;
- adapter class is settled — J2534 / MongoosePro JLR. ELM327-class devices cannot
  reach modules outside standard OBD-II addressing, so they cannot serve an SDD
  replacement. Adapter *ease of use* is still a first-class requirement.

All three are tracked in `docs/ROADMAP.md`. Do not create accounts, purchase
certificates, or connect to a vehicle on the owner's behalf.
