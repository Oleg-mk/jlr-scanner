# ADR-0047: two applications over one core - ProwlOne, the laboratory, and ProwlOne DX for the car's owner

- Status: **Accepted, 2026-12-09**, on the owner's word: «спершу записати
  рішення про другий застосунок, бо зараз у проєкті записано «один
  інтерфейс і одна назва»; винести спільну частину ProwlOne так, щоб нею
  міг користуватися і другий застосунок»; and the names, the same day:
  «ProwlOne — наша інженерна лабораторія. ProwlOne DX Personal —
  безкоштовний користувацький продукт. ProwlOne DX Professional —
  професійний діагностичний інструмент. ProwlOne Cloud — спільна серверна
  бібліотека», with the line «Engineered to discover». He set the direction
  itself on 2026-12-06, with the four decisions recorded in 5 below.
- Amends: `ADR-0006` (one adaptive UI) and `ADR-0021` (the product is named
  ProwlOne).
- Scope: the products, their names, and the crate boundary between their
  shells and what they share. The safety classes, `READ_ONLY` and stage 2 are
  unchanged: nothing is sent to a car that was not sent before.

## Context

ProwlOne is shaped like the place where knowledge is earned: the bench, bus
captures, adapter traces, a library folder chosen by hand, the seven steps
of the session. That shape is right for the owner and the testers, who
prove each function on cars, and wrong for a car's owner, who wants to plug
the cable in and read his car. On 2026-12-06 the owner decided on a second,
user-facing application over the same core. Its screens were drawn as a
clickable prototype and walked with him page by page from 2026-12-06 to
2026-12-09, outside this repository, filled from the library ProwlOne issues
and by ProwlOne's own rules.

Two records stand in its way: `ADR-0006` keeps one UI codebase, and
`ADR-0021` gives the product one name. So does the code. The shell's
composition - about 1,300 lines of `apps/scanner/src-tauri/src/lib.rs`: the
service-mode gate, the codes read before a clear, the recording into the
session report, the bench beside the real adapter, the run loops - takes
`tauri::State` and `tauri::AppHandle`, and every service module is private to
the shell crate. A second application could reuse none of it without copying
it, and a copy would have every finding on a car fixed twice.

## Decision

1. **Two applications, one repository, one core.** ProwlOne stays the
   engineering laboratory, the workshop and tester application: every
   function is earned there and validated by the testers' session files.
   ProwlOne DX is for the car's owner and takes only what ProwlOne has
   established. Never a fork of the code: a finding on a car is fixed once,
   in the core, and both applications carry it.
2. **What they share lives in `crates/app-core`**: the services - the
   adapter and its connection, the session and its library, the survey,
   module reads over CAN and K-line, standard OBD, live data, mileage, the
   passport, the configuration read, the battery, bus capture, the DTC
   clear, routines, the session report - and their composition, one type,
   `AppCore`, that a shell holds: the gates and the orders above included,
   and the run loops driven by the core itself, not through the shell's
   handle. It has no Tauri dependency. Each application's shell keeps its
   platform adapter only: its commands, under names that do not change, its
   windows, dialogs and file paths. The interface contract stays
   `app-contracts` (`ADR-0045`). The move changes nothing a ProwlOne user
   can see, and its tests move with it.
3. **One interface per application** (`ADR-0006` amended): each application
   has its own React interface, and within each one codebase for every
   computer it runs on. ProwlOne DX is a computer's application: the cable
   is a USB device on a computer (the owner, 2026-12-09: «телефон поки нас
   не цікавить»).
4. **The names: one family under the name the project already carries**
   (`ADR-0021` amended):
   - **ProwlOne** - the engineering laboratory: this application, as it is;
   - **ProwlOne DX** - the application for the car's owner, «Precision
     automotive diagnostics», one application in two editions: **Personal**,
     free, and **Professional**, the professional diagnostic tool. An
     edition is opened by the server's permit, never by a check inside the
     open client (5);
   - **ProwlOne Cloud** - the shared library on the owner's server (5);
   - the line under the names: «Engineered to discover».

   The rule of `ADR-0021` holds for each: no manufacturer's marks in a
   name, a badge or an icon. The prototype's earlier working name is
   dropped: a register check on 2026-12-09 found an earlier registration of
   it for software in general in the European Union. ProwlOne DX's
   directory and shell crate are made when its work begins.
5. **ProwlOne DX, as the owner decided it on 2026-12-06:**
   - its library comes from ProwlOne Cloud, never inside the installer: the
     part for one car, on the first connection to that car, kept and used
     offline after; Professional, and anything paid, is a rule of the
     server, never a check inside the open client;
   - its first release is for everyone, without a code, and it speaks its
     own words built from facts, not SDD's help screens;
   - it is AGPL-3.0, as the core is, in this repository;
   - it reads the car by itself once the cable is plugged in - the voltage,
     the VIN, every module's codes - and changes nothing without a person's
     confirmation. The line of `SAFETY_BOUNDARIES.md` that keeps a connection
     silent changes in the commit that makes it read, with its guard rule,
     as every stage-2 operation's does.

## Consequences

- The architecture guard's two rules that name the shell's files follow
  them: the closed routine type may be built by hand neither in the shell
  nor in `app-core`, and the scan for protocol and CAN logic outside the
  production crates covers `crates/app-core/src` as it covered the shell.
- `app-core` reaches the serial transport, so it is checked where the shell
  is: in the Docker step that has the system libraries
  (`scripts/preflight-shell.sh`), and left out of the slim workspace step,
  as `transport-serial` is. CI's Windows job tests the whole workspace and
  needs no change.
- `docs/ARCHITECTURE.md`: `app-core` joins the package list, and Tauri is the
  platform adapter only.
- ProwlOne's releases go on from `main`; the move is made on a branch and
  merged on the owner's word.
- The register check of `ProwlOne` that `ADR-0021` left to the owner before
  the public announcement now covers the family: one name carries all three.
- Left for ProwlOne DX: its interface (the prototype is the reference),
  ProwlOne Cloud, and the reading on plug-in.
