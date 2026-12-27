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
- Amended 2026-12-26 (at the end): ProwlOne DX is the application, the testers' too, and
  ProwlOne the workshop. Where the text below makes ProwlOne the tester application, the
  amendment holds.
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
     own words built from facts, not SDD's help screens (the possible causes of
     a code are such facts since 2026-12-27, `ADR-0054`);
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

## Amendment, 2026-12-20: one look for the three, kept in one file

- Status: **Accepted, 2026-12-19**, the owner's own proposal: «привести всі
  три застосунки до однієї лінійки ... проситься єдиний стиль в оформлені»;
  its points settled with him at the screen on 2026-12-20.
- Scope: the dress alone. No function, word of an answer, order of the page or
  request to a car is touched; the printed and the saved report are as they were.

1. **The look is `apps/look`**: in `look.css` the colours, five sizes of type and
   two weights, corners, the keys, the badges, the fields, the tables, the
   lettering of the name and the instruments; beside it the emblem and the
   dials' art. Its values are those ProwlOne DX was drawn with, word
   for word. Each application imports it and writes only its own layout.
   `Look.test.ts` fails on a colour, a size, a weight, a face or a corner written
   outside it, on a word fainter than 4.5 to 1 on any ground it stands on, and on
   a name the look does not have.
2. **Keys** (the forms of `ADR-0038` stay, their paint changes): what is pressed
   is metal with volume, what is switched lies flat with a lamp in it. Gold is
   for the one step a plate is for, dark metal for the rest; a key that changes a
   car carries amber words, and the switch of the service mode is red while it
   is on. The gold frame round what is in use is for the keyboard alone; after a
   click a field shows itself by its own edge, lighter while its list is open or
   one types in it (`apps/look/frame.ts`).
3. **The name** is lettered as in ProwlOne DX, with the family's line under it
   («Engineered to discover»), and says nothing of the state. The lamp that beat
   in it since 2026-09-13 is withdrawn («прибираємо миготіння»).
4. **The bench** (`ADR-0020`) is told in words on the plate over the work,
   *Bench — not your car · scenario 1*, as DX tells its digital model, and by
   its badge, in gold. The ground of its own colour is withdrawn.
5. **A state is never told by a hue alone.** A mark, a word or the light - dim,
   outlined, filled - says it beside the colour, so that it reaches an eye that
   mixes red and green.
6. **A window made small stays whole** down to the 640 points its frame now
   allows (it allowed 320, where the keys lay over the name).
7. **The frame is DX's too.** With the paint alone the two did not yet look like
   one line («нема відчуття лінійки продуктів»). The column at the left, the
   whole height, holds the name, the steps as a menu, the car and *New
   session*; the bar over the work holds the session and its car, and at the
   right its state, with the service mode in it; a section's steps stand over
   its name and its state beside it. What the sections hold, and in what order,
   is as it was.
8. **The instrument panel is DX's drawing**: 280 km/h and 8 000 rpm, red from
   7 000, as an instrument is marked and not as a threshold of ours. The
   person's own limits, the mileage, the gearbox and the switch of each dial's
   parameter - now the dial's middle - stay ProwlOne's.
9. **One grid of four.** The plates of numbers, the keys and the tiles under the
   instruments stand on quarters of the width, and on halves in a narrow plate.
   Where there are more than a row holds, the rows are as even as they can be
   and each fills the width («посади на сітку»); fewer keys than a row keep
   their quarter. In a narrow window the bar's state takes a whole line of its
   own.
10. **The scroll is DX's** («скрол роби за логікою і оформленням дх»), in
    `apps/look/glide.ts`: a push glides to rest, on the top of a plate where one
    is near; a long reading fits the window as a plate, and its rows pass under
    its title and the names of its columns, never cut, half a dozen of them at
    the least; the wheel moves what is under the pointer, and a spin stays with
    what it began on. The page stays one page, in its order. On a Mac the
    computer's own scroll is left alone.
11. **The engine beside the car.** Once the engine is chosen its picture - the
    owner's own, from DX - stands in the column under the car's, and beside it
    in a low window; both stay. Which engine a car had in which years is his own
    table, the one DX uses. Where one word of SDD's stands for two sizes of those
    years the chosen variant says which, or the VIN, and until then an outline
    stands there, as it does for an engine the car did not have: a picture is
    never a guess.
12. **No manufacturer's sign.** Until a car is chosen the application's own
   emblem stands where the car's picture will («щоб не було жодних питань»);
   the mark that stood there is gone. The emblem carries an eye where DX's
   carries its letters, and the application's icon is made from it: the whole
   emblem from 64 points up, the eye alone below.
13. **Night and day.** The night is the look the three were drawn in and what a
    first start has; the day is for bright light, where a dark screen gives back
    the sky and its small words go first (reckoned for a laptop in the shade:
    1.7 to 1 by night, 2.5 to 1 by day; indoors both are read alike). It is the
    same names with a second value each (`look.css`), one small switch by the
    languages with a sun that is lit while the day lasts, a fade of a quarter of
    a second, and the choice remembered (`apps/look/day.ts`). Two looks and no
    more: not the computer's choice, not the clock's. The instruments and the
    chart stay dark by day, as in a car; paper is as it was. `Look.test.ts` holds
    the day to every rule of the night. ProwlOne has it since 1.2.26, and the
    page of DX since the same day, with the whole of the shared look: it writes no
    colour of its own any more.
14. **The glide asks no more than the computer has.** The first tester's old
    laptop could hardly scroll 1.2.26. The glide of point 10 is drawn from the
    window's own thread at every frame and took five times the processor time of
    the computer's own scroll. A computer with four processors or four gigabytes
    keeps its own wheel from the start; on any other, once half of the last dozen
    frames of a glide come late, the wheel is given back for as long as the window
    is open. With it goes what has to be drawn anew at every step: the corners cut
    under the bar and the edge that fades. A table still rests on a whole row. The
    two longest lists of
    a car, its passports and its configuration, wait closed until they are asked
    for; and the live readings, which he did not find, go by that name, with a key
    over the map and a step in the column that lead to them.

## Amendment, 2026-12-26: ProwlOne DX is the application, ProwlOne the workshop

Status: accepted on the owner's word («Так, DX основна», 2026-12-26). The proposal was his:
that the testers move to ProwlOne DX, and that everything is developed from then on by what
its files bring.

Decision 1 made ProwlOne the tester application and let ProwlOne DX take only what ProwlOne
had established. What the testers wrote in two weeks went the other way: the first of them
looked twice for the live readings and did not come to them; the third asked, point by
point, for short pages, a car that names itself, one key for the whole check and one file to
send. All of that is what ProwlOne DX is, and none of it is worth making twice.

1. **The testers' application is ProwlOne DX.** It is given to them one at a time: the third
   tester first, the others after his first good file. ProwlOne stays on their computers;
   the two stand side by side and open the same copy of the data.
2. **A new function is made in the core and shown in ProwlOne DX first.** It is established
   as before, by a car's file and once for every car that goes by the same way, whichever
   application the file comes from. "Takes only what ProwlOne has established" falls away.
3. **ProwlOne is the workshop**: single reads by hand, listening to a bus, standard OBD-II,
   whatever has to be looked into. It has every mending of the core by itself. Its look and
   its pages are not worked on any more; what misleads in them is still mended.
4. **A tester's wish of comfort is ProwlOne DX's.** A fault is mended in the core, and in
   each window that has it.
5. **Both go out together under one version and for the same computers**: 64-bit Windows,
   the 32-bit one that the first tester's laptop runs, and the Mac, where two of the four
   testers are. ProwlOne DX's window goes down to that laptop's 1024 pixels.

Unchanged: one repository, one core, never a fork; the editions and ProwlOne Cloud
(decisions 4 and 5); the data issued by name and never in an installer; the safety class of
every operation and the confirmation of each that changes a car.

## Amendment, 2026-12-27: the look's rules stand in one place

Status: the owner's order of that day, to hold the whole of ProwlOne DX against the rules of
its look. They stood in five places, and it showed: the shared plate of 2026-12-20 is a grid,
and the live tiles of ProwlOne DX, drawn as a line of words, had their value pushed onto the
name's line without a test or an eye noticing.

1. **The rules a page keeps are `docs/DX_LOOK.md`**, changed in one commit with what they
   speak of.
2. **A corner is asked for by the look's name**, as a colour is, and `Look.test.ts` holds it.
3. **One leopard in the whole window**, the owner's wide drawing with the rain of fault codes:
   whole on the first page, where no car is known, and in the corner of every page its head
   with the rain behind it. The application's icon keeps the square one.
