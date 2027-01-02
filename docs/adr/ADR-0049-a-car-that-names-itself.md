# ADR-0049: a car that names itself - ProwlOne DX reads the car from the moment it is plugged in

- Status: **Accepted, 2026-12-20**, on the owner's word: «Так, починаємо», to the
  plan put to him the same evening - ProwlOne DX made an application over the
  common core, in which the car is connected, recognised by itself, checked, and
  shown on three pages first: the overview, the faults, the network. He had
  decided the reading itself on 2026-12-06 (`ADR-0047`, decision 5).
- Amends: `docs/SAFETY_BOUNDARIES.md`, the rule that a connection transmits
  nothing, for ProwlOne DX alone; `ADR-0020`, how the bench's car may be.
- Scope: one read-only request, where it is sent and who may ask for it; the
  second application's shell and window. Nothing new is written to a car.

## Context

Every read of this product begins with a car a person has described: its
programme and year say which module sits where. ProwlOne is for people who know
their car's programme. ProwlOne DX is for the car's owner, who plugs the cable in
and should be asked nothing.

The number every module carries, the VIN, says the programme and the year, and
the VIN tables that read it have been in the library since F13. What was missing
is the read that comes before the car is known. SDD makes it: it asks for the
standard identifier `0xF190`, one address after another until one answers with a
VIN, at addresses most of JLR's cars share.

## Decision

1. **One request, `22 F1 90`, in SDD's order.** `AppCore::identify_vehicle` asks
   one module after another and ends at the first VIN. Each ask is an ordinary
   prepared read (`ADR-0012`): the route is resolved from the library's records,
   the transaction is built by the one builder, and the class is `READ_ONLY`.
   SDD's last resort, an older request to the modules of the oldest Jaguars, is
   not built: those cars are chosen from the list, by hand.
2. **The order is knowledge, not code**: `car_number_addresses.json`, ten steps -
   the parking brake at `0x7B4` and at `0x756`, the body module at `0x726` on the
   high-speed bus and on the medium-speed one, the engine's at `0x7E0`, then by
   29-bit identifiers the parking brake, the body module, the engine's, the audio
   module and the gateway. The records stand under a programme that is no car
   (`CAR_NOT_NAMED`): a car that is described never meets them, and the list of
   cars does not show it. They ship with the application, so a car can be asked
   before any library is there.
3. **What the number says is the tables' word.** Programme and year place the car
   on the list, the engine is taken where the tables' words point at one, and
   where they name no car of the list the person chooses: nothing is guessed. Of
   two rules that claim one number, the one that stands wholly inside the other
   is the car's own - SDD writes the Evoque Convertible's so, beside the Evoque's.
   A marker of a programme stands until the next begins, so that a Discovery 4 of
   2011 is one of MY10.
4. **Only ProwlOne DX asks by itself.** Its window asks once a cable is there and
   the data are read, again every three seconds for two minutes - the time to plug
   the cable in and switch the ignition on - and then only when the person asks:
   a request wakes a sleeping car, and one kept awake all evening empties its
   battery. In ProwlOne a connection sends nothing, as before; its shell does not
   offer the request, and the architecture guard holds it to that.
5. **The consent is the confirmation.** The service mode of `ADR-0036` is a switch
   of the workshop's application. In ProwlOne DX the person is told what an
   operation does to which blocks and confirms it; from that moment to the end of
   that one operation the mode is on, and then off. The operations are the two
   that a car has answered: the clear of fault codes, and the reading of the
   blocks behind a gateway. The gates of the core are untouched: a clear needs
   codes read in this session, and every operation is on the record.
6. **The digital model is the bench, in the owner's words** («цифрова модель»).
   Its car calls itself by a number its own tables read, with a serial number of
   zeros that no car carries. It is an ordinary car, where the bench shows as much
   as it can at once: what its configuration leaves out is not there, three
   modules at the most report faults, and all have counted the same kilometres.
   Its low battery is a switch of its own; the scenarios 998 and 999 show an
   engine's module that takes its time and a line on which nobody answers. Every
   page says that it is not the person's car.
7. **The window is the prototype the owner accepted**, carried into React with its
   markup and its styles as they stood (`apps/dx/frontend`), in three languages,
   over the shared look. What a page shows is worked out from the core's answers
   and decides nothing the core has decided. A page that is not connected to the
   core yet says so and shows nothing made up.

## Consequences

- `docs/SAFETY_BOUNDARIES.md`: the line that kept every connection silent now says
  which application asks, what and how long; the table of `READ_ONLY` operations
  has the row `car_identifications`.
- `scripts/check-architecture.mjs`: only the second application's shell may offer
  `identify_vehicle`; the core calls it from one place; DX's shell offers the
  commands of its pages and no routine run; its window is held to every rule
  ProwlOne's is.
- The session's file has a list of its own for it, the silent addresses with the
  one that answered: a tester's file says which module gave the number.
- Two applications in one repository: the Tauri tool takes the first project it
  finds, so `.taurignore` leaves it ProwlOne, and DX is built by
  `node scripts/dx.mjs build`. The contract types are written for both windows.
- The years of a marker and the rule inside a rule serve ProwlOne too: its list
  and its reading of a VIN come from the same core.
- Left: the six other pages; the cars' data from ProwlOne Cloud in place of a file
  the person chooses; the first car at the other end of the cable.

## Validation

`IMPLEMENTED`, `FIXTURE_TESTED`. On the bench, with the owner's library: of the 54
cars of the list that have data, 48 name themselves at once and are placed under
their own programme and year, and the Freelander 2 of 2011 does once its engine is
said, for which its body module waits on the bench; the five oldest Jaguars are out
of the search's reach, as the platform data say, and are chosen by hand. The three
pages of every car were held against what the core itself answers for it. No car has
been asked `22 F190` by this product yet. Seven configuration reads of three models
have each carried the VIN, which says that the modules hold it.

## Amendment, 2026-12-21: the mileage and the battery

On the owner's «продовжимо, далі», the next two pages of the plan, carried over
from the prototype as they stood: «Пробіг по блоках» and «Акумулятор».

- **The check ends with the battery.** The blocks the data say keep the battery
  monitor's values, of those that answered the check, are asked through
  `ADR-0030`'s read, the gateway's first: on the first car read it gave every one
  and the body block refused them. A block that stayed silent is not asked again,
  and nothing is asked of a car whose blocks keep none. DX's shell offers the read
  and its state, and the guard's list has them.
- **The core says what it could not ask.** The mileage survey names the modules
  whose data name a mileage and that it could not plan, so the page counts the
  blocks not read yet instead of leaving them out. A battery value carries the name
  its data give it beside the number: a battery type is «AGM 70Ah 760CCA», not 1.
- **A new session forgets the battery** with every other read of the last car.
- **The grade is the prototype's** (accepted 2026-12-15): charge, drain and age,
  each by its own limits, the worst of them the whole. A state of a relay's record
  is a fault where it is not zero and its name, where it has one, says a fault; a
  position is none.
- **The digital model's battery is the prototype's model**: in good order in
  scenario 0; in any other, by the car and the number, one car in eight draws too
  much asleep, one is half charged and one has served more than five years; with the
  low battery's switch a flat one, read anew at once; its relay box has found
  nothing; its type is one JLR's own list for the block names.

`IMPLEMENTED`, `FIXTURE_TESTED`: both pages of every car of the list were held on
the bench against what the core answered for it.

## Amendment, 2026-12-21 (later): the configuration

On the owner's «робимо сторінку Конфігурацію», «Конфігурація і програми блоків»,
carried over from the prototype as it stood.

- **The configuration is the check's own read.** The page shows the parameters by
  the prototype's rule, in our words for SDD's texts; the core hands over, with a
  parameter SDD's editor shows, every value SDD lists for it.
- **The software is read when the page asks**, once a car, from the blocks that
  answered: `ADR-0027`'s passport and `ADR-0033`'s comparison. DX's shell offers the
  read and its state, and the guard's list has them. The core hands over the
  assemblies the catalogue carries for each block. Writing either - the configuration
  or a block's software - is in plans.
- **The digital model's blocks carry the catalogue's parts** (one in nine on another
  scenario a strategy the catalogue does not name), and its configuration says what its
  VIN and build say, with no undefined value and no error.

`IMPLEMENTED`, `FIXTURE_TESTED`: the page of every car of the list held on the bench
against what the core answered for it.

## Amendment, 2026-12-21 (evening): the live data

On the owner's «далі Поточні дані», «Поточні параметри» carried over from the
prototype as it stood.

- **The reading is `ADR-0022`'s**: DX's shell offers the live read, its state and its
  stop, SDD's general list (`ADR-0044`) and the parameters' names in our words
  (`ADR-0025`); the guard's list has them. The window reads while the page is open.
- **The page opens on the engine block's two speeds, coolant and load**: what SDD names
  for the car where it does, else the general list's standard parameter (`0xF4..`),
  never one SDD names for the block type alone (`ADR-0022`, amended 2026-11-15).
- **What a block is, is not watched**: the core marks an identifier that holds a text or
  a block of the configuration (`passport`), and gives each parameter's unit; neither
  changes ProwlOne.
- **The digital model's engine block holds the standard engine parameters** of the
  general list - a choice of the model, not evidence of a car.

`IMPLEMENTED`, `FIXTURE_TESTED`: the page of every car of the list held on the bench
against what the core read.

## Amendment, 2026-12-21 (night): the history of sessions

On the owner's «далі Історія сесій», carried over from the prototype as it stood.

- **A real car's history is the sessions this computer kept** of it: the copy each
  session writes of itself, in the application's own folder. The core reads them back
  and DX's shell offers that one read; the guard's list has it. A file is the car's by
  the number the car gave of itself; one that holds none counts for a car that gave
  none, by its programme and year mark. Nothing is written by the reading.
- **What a session was**, by the prototype's rules: the blocks the check asked and how
  they answered, a block's codes from its last read before a clear, what was cleared,
  the voltage, the kilometres, the gateways read through, the live values.
- **The digital model keeps nothing** (`ADR-0020`): its history is the model's own,
  made in the window as the prototype made it, and says so.
- **Free**, the comparison with the session before included (the owner, 2026-12-15:
  «даємо всім»); every car's history is Pro.

`IMPLEMENTED`, `FIXTURE_TESTED`: the reading of kept files in the core's tests, the page
in the window's, and on four models in the built window. No kept file of a real car has
been read by the page yet.

## Amendment, 2026-12-22: tests and service

On the owner's «далі Тести та сервіс», carried over from the prototype as it stood, opened
by «Після обслуговування» (his decision of 2026-12-21).

- **The procedures are `ADR-0036`'s step 2**: the self tests and the resets of its
  reviewed table that the core runs on this car, as SDD's own data runs them. DX's shell
  offers the run, its state and its stop; the guard's list has them. No operation is new:
  the consent of the service mode is the person's confirmation of one procedure, on until
  that procedure ends (decision 5).
- **Free and Pro**: the self tests and the counters run in Free; the learned values and
  the records are Pro.
- **After the maintenance**: a new battery, an oil change, the service interval, each the
  procedure the car's blocks declare for it, run where the core runs it and otherwise
  shown with the reason. The core says of a reset of the reviewed table what it does even
  where it does not run it (`line_kind`); nothing else in it changes.

`IMPLEMENTED`, `FIXTURE_TESTED`: the window's tests, and the built window on the models of
the list. No procedure has run on a car yet.

## Amendment, 2026-12-22 (afternoon): a car's battery before its number

On the owner's «Так, роби», after the first real cable (journal, 2026-12-22, afternoon).

- **Decision 4 is changed**: the window asks for the car's number once its cable sees a
  car's battery, 9 V or more (`ADR-0030`, amended the same day), not once the cable is
  there. While it sees none, the overview says to put the cable into the car's
  diagnostic connector, and that a cable already there means a flat battery; the
  voltage is `—`, and no warning is shown. The voltage is asked every 1.5 s while the
  window waits for a car, so the car is met moments after the cable goes in, and the
  two minutes of asking begin then.
- **What was read stays when the cable leaves the car.** The battery is taken to be gone
  after three readings running under 9 V, so that an engine's start is not taken for it;
  when it is back, the car is asked for its number and the same car keeps what was read.
- A cable that does not measure (`OFF_SCALE`, `UNSUPPORTED`) is asked as before.

`IMPLEMENTED`, `FIXTURE_TESTED`: the window's tests. With the real cable in no car the
same day, the window said so from its first second, showed no voltage and no warning,
and asked the car nothing in two and a half minutes; the digital model met, named and
checked its car as before.

## Amendment, 2026-12-22 (evening): the history by the car's number

From the outside review of the day (journal, 2026-12-22), on the owner's «Так, далі».

- **A session begun for a car that has named itself opens with the asking that found its
  number.** The shell offers `begin_session_for_named_car` beside `begin_session`, and
  the guard's list has it; the window takes it when a car has named itself or has been
  chosen after giving a number the data do not know. Before, every new session dropped
  the asking, and the history, which finds a car's sessions by that number, found none.
- **The history tells three things apart**: a block that gave its codes, one that was
  silent, and one that answered without them (`untold`: a refusal). A block read
  through its gateway is the session's, with its codes; a K-line read keeps its codes
  in its record (`fault_codes`), and the history reads them there.

`IMPLEMENTED`, `FIXTURE_TESTED`: the core's tests of the session begun for a named car
and of the history; the window's tests. No real car's file has been read by it yet.

## Amendment, 2026-12-22 (night): a confirmation is given on the car in hand

From the second outside review of the day (journal, 2026-12-22, night), its
findings 02, 05, 09 and 12, on the owner's «по черзі» and «Виправляй кожне зауваження
системно».

- **A confirmation names the session's run it was opened on.** Every cable out, car
  gone, car met and car chosen moves the run. A window of a clear, a procedure or the
  reading behind a gateway that is still open when its car leaves the cable says so,
  offers only "Закрити", and does nothing; the session refuses a confirmation of
  another run at the moment it is given, and again after the wait for the consent.
- **The car is in hand only where it answered.** A check in which no block answered
  says nothing of a car at the other end of the cable. A model is not checked while no
  battery stands behind the cable, and the list of models says why; an engine chosen
  for a car that has left the cable is kept for when it is back, and nothing is read
  meanwhile. The live values stop when the car leaves, and go on when the same car is
  met again. A cable that does not measure its voltage is asked as before.
- **The reads must be over the link the core holds.** The voltage's answer says the
  link the core holds after it (the core ends the link on the first reading under a
  battery's; the window keeps its own three readings for the battery it shows). A
  block read over another link is read again before a clear or a procedure is
  offered on it: the faults page and the procedure's details offer "Прочитати коди
  знову" instead, and the clear and the run are given on what the person sees then.
  The person reads them; the window does not read them on its own just before the
  clear, so that what is confirmed is what was seen.
- **A car that gives no number and is back on the cable** is checked again from the
  plate that says it is not known, where the overview offers no such step of its own.
- **The car's own number stays its own.** A model chosen for the car in hand keeps the
  number it named itself by, and the same model keeps what that number said of it,
  its year with it; the history is asked by that number. Where the year of the car is
  not known, the model's years are shown, not the first of them as the car's.

`IMPLEMENTED`, `FIXTURE_TESTED`: the window's tests, each seen to fail first on the
window as it stood - the three windows left open as their car left and another of the
same model was read, a model chosen with no battery, a check with no answer, an
engine chosen with the car gone, the live values, the same model chosen again, the
reads over an earlier link, the plate's check again, the year not known; and after the
change the same car back, the digital model put on again, a cable that does not
measure, another model chosen. The core's test of the link in the voltage's answer.
The built window on the digital model: a fresh check offers the clear, the clear and
a self test go through the real core with the reads' link. No car.

## Amendment, 2026-12-22 (night, later): the history as the sessions were written

The review's findings 08, 10, 11 and 13.

- **A K-line read's codes are in the history.** Its record names the operation by its
  own name for DS2 and KWP2000 alike; the history took only the window's names for it,
  and so lost every K-line block's codes. It takes the record's name now, and the
  window's too for a file that has them; a read with no code is a block with none, one
  whose record holds no codes is a block whose codes are not known.
- **A code the gateway may have given is kept so.** A block read through its gateway
  whose part number was not told from the gateway's - or whose record does not say - is
  kept as one whose codes the gateway may have given; the report says so, of this
  session and of a kept one, and the comparison says nothing certain of such a code.
- **A folder of sessions that cannot be read is said so.** No folder yet is no session
  kept; any other failure to read it is an error the window shows, and an entry the
  system will not give is counted with the files not read.
- **Kilometres are set against kilometres.** Two sessions are compared only in the same
  unit, the difference says its sign once, and a reading kept without its unit is not
  taken for kilometres.

`IMPLEMENTED` / `FIXTURE_TESTED`: the core's tests - a session written by the session's
own writer with a DS2 block and a KWP2000 block holding codes, read back by the history;
three gateway rows told apart, not, and not said; a missing, a broken and a mended
folder - and the window's: the gateway's caveat in both reports, the kilometres up, down,
the same, in miles and without a unit. Each but the cases added after the change was
seen to fail first.

## Amendment, 2026-12-25: a cable taken out in the middle of something

- **A report is the document of its own session.** It is kept as the session stood
  when it was opened: another car put on the cable while it is open changes nothing in
  it. An open report of the past had taken the number of the car that came.
- **What came of a clear is told, wherever the car is by then.** An answer that came
  after the car had left the cable was dropped, and the window said that the codes could
  not be cleared and to try again, also where they had been. It says now what the core
  said, block by block, and which were not asked any more. A procedure the window lost
  with the cable is one whose end is not known, and no longer one that could not be
  started.
- **Nothing waits for an answer that will not come.** The key that reads the codes
  again, and the reading of what the blocks run, are free again when the car leaves, and
  the second begins again by itself when the same car is back.
- **No check is offered of a car that is not there**: with no battery behind the cable
  the overview's key is off.

`IMPLEMENTED` / `FIXTURE_TESTED`: five tests of the window, each seen to fail first.

## Amendment, 2026-12-25 (night): the number is asked again whenever the link has moved

On the owner's word («я закрив би ці три вади, по одному невеликому виправленню на
кожну»), the first of the three findings open since the third outside review
(2026-12-23).

- **The link that moved is a car to be asked anew.** The core ends the link to a car on
  the first reading under 9 V and on every new connection of the cable. The window took
  the car for gone only after three such readings, so after a shorter break it kept the
  first car's name over whatever car was there, and a read of its codes made them the
  ground for a clear. It now does nothing with the car from the moment the link has
  moved, and asks for the number at the first reading with a battery. The same car keeps
  what was read; another begins its own session. A confirmation given before the break is
  refused, as after any other.
- **A check is of one link.** Where the link moved in the middle of a check, it is begun
  anew, once the car has named itself.
- **Three readings still decide what is shown of the battery**, so that an engine's
  start does not say that the cable has left the car. It costs one asking of the number.
  In the testers' own sessions no reading stood under 9 V between good ones (818 of
  them, the lowest 9.9 V), and no cable was taken up again.
- **Codes read before a clear or a procedure are history until the block is read
  again** (`ADR-0036`, amended the same night). Where the look after it could not be
  made, the block's codes stay listed, the page says that what it holds now is not known,
  and offers to read it; the clear is offered after that.

`IMPLEMENTED` / `FIXTURE_TESTED`: three tests of the window, each seen to fail first. No
cable was pulled for them, and no car.

## Amendment, 2026-12-26: the session's file for us, the check made again, an installer

On the owner's word («далі інсталятор DX»): what a tester's first car needs of the
application.

- **The session's file is saved where the person chooses** (`save_session_file`). Its
  name and what is in it are the core's, as in the session's own copy
  (`AppCore::save_session_report`); the shell asks for the place, in Downloads first, and
  the window hands over no text of its own. Refused for the digital model, which writes
  nothing (`ADR-0020`), and in the folder the data are in, where a file more stops them
  loading. The key stands in the report of the session under way - not of an earlier one,
  nor of this one once another car has begun its own - and on the overview where the car
  gave no number, or one the data do not know: what was asked and what came back is in
  that file, and it is there that we need it most. The window says where the file is, and
  that the car's VIN is in it if the car gave it.
- **After every check the report and the check made again are offered**, beside the one
  main step. The check again was offered only where a whole line had been silent, and the
  report only where there were no codes. It is the main step where the car on the cable
  has still to be met; it is off without a car, and over a reading that is under way.
- **An installer**, unsigned, for 64-bit Windows, made as ProwlOne's testers' one is
  (`apps/dx/src-tauri/tauri.alpha.conf.json`) and by the same job of CI, under a name of
  its own. The data are never in it. The window opens in the middle of the screen and no
  larger than its room: 1440 by 900 is more than a laptop of 1366 by 768 has.
- **The version is said** (the owner, the same day: «для дх потрібно додати номер версії,
  щоб нам було зрозуміло що ми правимо і коли»): at the foot of the left column, at every
  height of the window, with the day it was made; at the end of a report, the version that
  read the car, an earlier session's from its file. The session's file names the
  application beside its version (`application`): two of them stand on one computer over
  one core. The number is the one both carry (`ADR-0047`).

## Amendment, 2026-12-26: the data by a code

Where ProwlOne DX's data come from is `ADR-0050`: the person types a code, the application
brings what every car needs and the models the code names, and the piece of any other model it
opens when a car names itself as one. The key that chooses a file stays beside it.

## Amendment, 2026-12-26: when a code was set

The page of faults, the report and the history say when each code was set, as its module wrote
it down, and the page can gather the codes by the distance they came at: `ADR-0052`. A check
asks it beside the mileage and the battery.

## Amendment, 2026-12-26: a second list on «Тести та сервіс»

SDD's service procedures of the car, whole and step by step, to be read: `ADR-0051`. The page's
first list, what DX runs, is as it was.

## Amendment, 2026-12-28: the digital model has a page of its own

The owner, of the model's box at the foot of the side column: «зараз у нас цифрова модель займає забагато місця в наві
панелі, якщо ми її оформимо в одному стилі з існуючими назвами сторінок, і по кліку розгортаємо робоче вікно з правої
сторони, там робимо вибір сценарію». Drawn and shown to him the same day, and built on his «Так, будуємо».

- **One line in the side column and a page behind it**, the thirteenth: the catalogue in the owner's pictures, eighteen
  models, and beside it the years, the engine, what is wrong with the car and its ignition. The box had left room for eight
  names of the twelve pages in a window of 1440 by 900; all of them are in sight now from 1050 by 700 up.
- **The model has an engine from the start** (decision 6 had left it to be asked for, as of a car that does not say it): the
  first of its years, with the others beside it to choose from. Nothing on the way stops to ask.
- **What is wrong with it is chosen in words** and not by a number: a sound car, faults, misfires, a worn clutch of the
  gearbox and a gearbox that is still learning (both the same day, with `ADR-0057`), an engine's module that takes its time,
  a line on which nobody answers, a low battery. What this car, its engine or its gearbox cannot show is said to be not for
  it, and cannot be chosen. A person sees a number only where there are sets of faults to go through: 994 of them, since the
  gearbox took two.
- **A press is taken whatever the core is doing.** The model that stands in the core is the car its session described last, and
  while the blocks of a car are being looked up nothing about it can be changed. The window puts one thing on at a time, the
  last one pressed, and keeps what was pressed in between until the core is free.
- **A car on the cable is not left for a model without a word.** Where it is being checked or has been read the window asks
  first; once the model is taken off, that car is checked again.
- **Its plate stands over every page but its own** and has a key that leads there, with the way back to the page it was
  pressed on.
- **The steps to a closed page lead a person with no cable to it**, and the page that was asked for opens by itself once the
  model's ignition is on and its blocks are checked. Of a model that the person's code does not open, the steps and the page
  say which ones it does open.

The page sends nothing to a car, and the model keeps nothing (`ADR-0020`), as before.

**2026-12-29** (`ADR-0058`): the model has two more troubles, for the page «Паливна суміш»: an engine that sucks in air
and one short of fuel under load. They can be chosen where SDD has the check for the car and its engine. The sets of
faults to go through are 992 now. The gearbox's two are there for the older six-speed one as well since the same day
(`ADR-0057`, amended).

**2026-12-29, later** (`ADR-0059`): two more, for the page «AdBlue»: a diesel that warns about its exhaust fluid, and one
whose tank is filled too far. The sets of faults to go through are 990, and the model's page is the sixteenth. With eleven
rows the list of what may be wrong no longer goes into a laptop's window whole, so it is told in another order and scrolls:
what the chosen car can show stands first and what it cannot after it, and the list moves between the fields over it and the
keys under it, which stay where they are. The key of the ignition is in sight in every window.

**2026-12-30** (`ADR-0057`, amended): one more, for the gears of the nine-speed gearbox: its fourth gear does not engage, and
the fifth does not either, for one clutch serves both. It can be chosen where SDD has that check. The sets of faults to go
through are 989.

## Amendment, 2026-12-31: what Professional opens, and every car's sessions

On the owner's «Так, будуємо» to the order put to him the same day. Who has Professional is the card's word (`ADR-0050`,
amended the same day): every tester has it.

- **With it nothing is locked**: the learned values and the records are run as the counters are, the report before buying
  (`ADR-0062`) is read, and no key leads to Pro any more. What of Pro's table is not made yet says «у планах» there, where it
  had a tick.
- **Every car's history is built**, the second view of «Історія сесій»: the sessions this computer kept, by the car, the one
  read last first, this one's own among them. A car is known by its number; one that gave none is told apart by its model and
  years alone, and says so. A word typed finds the car by its model, year or number, and a code the sessions that had it.
- **It opens without a car**, where this computer has kept a session: a workshop looks up yesterday's car with nothing on the
  cable. What is of the car on the cable waits for it there, closed as a page is (2026-12-27).
- **The words of a code are its own car's data's.** The list has the codes bare; a session that is opened is read whole, with
  its own model's part of the data beside that of the car in hand, and of a third car nothing stays (2026-12-21). Where a newer
  edition has come since and the part is not on this computer, it is asked of our server first, and without it the code is
  shown without words.
- Two sessions of one car stand side by side there as they do in this car's own, and the report of another car's session is the
  paper of its check, with that car's name over it: nothing is asked of a car for it.
- **What is free stays free**: the check, the codes and their clearing, the mileage and the crashes, the battery, a car's own
  history with its comparison.

The core offers DX's shell three more reads of the kept files (every session, one of them whole, whether there is any), and
the guard's list has them. Nothing is written by them, and nothing of them goes out.

`IMPLEMENTED`, `FIXTURE_TESTED`: the core's tests, the window's, and the built window with a code of each edition over made-up
sessions of eight cars. Three hundred files, 571 MB, are read in 0.4 s on the owner's computer, in 1.7 s the first time.

## Amendment, 2027-01-01: a session's file is opened

On the owner's «Так, починаємо» to the first step put to him after the first real car: SDD opens a session carried from another computer,
and here its file could only be saved. A tester's car is looked at on the developer's own screen now, and a workshop's on its second computer.

- **«Відкрити файл сесії» stands in the head of «Історія сесій»** and opens the computer's own window for choosing a file, at the folder of
  downloads. The file may be ProwlOne's or ProwlOne DX's, of this version or an older one.
- **The session stands among its car's own**, by the car's number, marked «з файлу», and is everything a kept one is: looked at, set side by
  side with another of the same car, printed as the report of its check. It is not written among this computer's sessions and goes when the
  program is closed; the page says so. A file of a session that is kept here anyway is that session.
- **Its codes have the words of its own car's data.** Where the part of that model is not on this computer, the code of access brings it, and
  the file is read once more; without it the codes have their numbers alone.
- **A file that is not opened says why and what to do**: it cannot be read, it is no session of ours, it is of the digital model, no car was
  read in it. The words come into sight by themselves, where the window is small and they stand under a long list.
- **It is Professional's, as every car's sessions are**, and every tester's code has it. With it the page needs no car on the cable and no
  session kept here, since a file can be opened on a computer that has never seen a car.
- **Nothing is sent and nothing is written**: DX's shell has two calls more, the window in which a file is chosen and the read of the one that
  was, and one less, whether any session is kept here; the guard's list has them.

Two things of the history were set right on the way. A clear that got no answer is told, in the row, in the details and in both papers: whether
the codes were cleared there is not known. And a session in which no module gave its codes says that, where it said «кодів немає у 0 блоках».

`IMPLEMENTED`, `FIXTURE_TESTED`: the core's tests and the window's, and the built window on a hidden desktop with the computer's own file window,
in three languages and five sizes: two files of a tester's real sessions, one of each application, on a computer with no session of its own,
and made-up ones beside eleven kept.

## Amendment, 2027-01-02: the digital model says which engine and which year it has

On the owner's «Так, виправ», to a fault seen while the window was being recorded for prowlone.com (`ADR-0066`): the model of a Discovery with
the 3.0 V6 said in its configuration that it has 4.2 litres. Three things stood behind it.

1. **A setting was not written where the product reads it.** Since 2026-11-23 the product takes a setting's options as they stand in the byte, the
   way SDD lists most of them, and shifted down for the few it lists so. The bench went on shifting every one. Of the settings whose bits do not
   begin at nought two in three came out otherwise than they were meant, as another option of the list or as its "undefined". An option is
   written by the same rule it is read by now (`ccf::lists_shifted`).
2. **The engine was drawn from the list like any other setting.** The window tells the model its engine by JLR's code (`AJ126`, `306DT`), as
   its own catalogue has it: the kind alone, which described the car until now, makes one engine of a 2.7 diesel and a 3.0. The bench looks the
   code up in one table (`crates/bench-vehicle/src/engine.rs`): what the engine burns, how it breathes, and what SDD's lists call it. Where a
   car's list has none of those names it says "undefined", and no other engine is named. The car's number stays as it was; it speaks of one
   engine whichever was chosen, so the fuel goes by the engine too. An engine the table does not know fails the shell's test.
3. **One list was read in the wrong form, on a real car as well.** SDD lists the two engines of the F-Type of MY14 shifted down (`0x0C`, `0x10`),
   and the same two for MY16 as they stand (`0x60`, `0x80`). The form is chosen by which more of a list's options fit, and with the error's mark
   counted the two came out even. The mark is the whole field in either form, and is not counted now. Of 16,378 settings of one byte whose
   bits do not begin at nought this changes that list alone; a tester's F-Type had answered `0x60` and had no name for its engine.

**Its year had the second of these faults too**, seen in a picture of the mended page: an F-Type of 2014 said 2009.5. SDD calls a year
`MY201400` and on half of the cars puts no words beside it, and the bench knew it by its words. It goes by the name first now, and by
the words after that: on one car SDD puts 2012 in words beside the option of 2010.

**The model is never without its gearbox's module, nor without the screen its multimedia network is read through.** With every setting
in its place some drawn ones ruled them out: eight gears beside an engine whose gearbox SDD defines for six. The setting that
decides about either holds an option the module is there with. Every other module is there or not as the car is equipped.

**An engine SDD leaves without words has ours**: «AJ133 5,0 л» where the page said `AJ133_50`. A real car's page says so as well.

Counted over the catalogue, 150 pairs of a car's years and an engine whose configuration is read and lists engines: 2.2.9 has the right engine
in 7, another one in 24 and none in 119; now 136 are named and 14 are undefined, SDD having no name for them. The fuel was another in 18 and is
the engine's own in all. Of the 9,771 settings the window shows, 488 had been undefined; 17 are, those 14 engines and three that have nothing
else in their list. The model is as large as it was: 34 modules of 41 answer, on the average.

`IMPLEMENTED`, `FIXTURE_TESTED`: the tests of the bench, of the core, of the shell and of the window, and the built window on a hidden
desktop on six cars in three languages. No car was asked anything new.

## Amendment, 2027-01-02, the second: the digital model is one car of one country

On the owner's «Так, впорядкуй». What neither its number nor its engine says was still drawn, every setting by itself, out of the list SDD
has for it, and made a car that nobody sold: a Discovery with two driven wheels, maps of South America beside a radio for Australia, an
alarm without the sensors its own memory names, a battery of 90 A·h on one page and of 70 on the next. The show on prowlone.com is open to
everybody, and who knows the make sees it at once.

1. **One table for every car of the catalogue** (`crates/bench-vehicle/src/equipment.rs`). The side of the wheel, which the car's number
   says, decides the country, Britain or Germany, and with it the tongue, the measures, the maps, the radio and the lamps. The number and the
   make say the driven wheels. What another page of the model speaks of is fitted. Where the settings of the testers' cars all said the same, a
   European car's say it too. What a buyer may have either way is drawn as before.
2. **One battery.** It is of a type that every module that watches the battery has in its own list; the configuration names it, and the module
   answers with it.
3. **What was chosen is written last.** SDD has two settings in the same bits here and there, the telephone and the weight of a passenger in
   one byte, and the second was drawn over the first. And where SDD keeps the two bytes of one number as two settings, they are of one
   number: 26,000 km and 365 days to a service.
4. **Its number says the year of the car described**, where SDD's tables know that year of it. It said the first year of the car's
   generation whichever was asked. The window's list asks for that first year, so nothing in it changed; it was seen when the show on the site
   was recorded as a car of 2015 (`ADR-0066`).

**A fault of the product came to light by it.** SDD calls two options of one list by one name: of a Range Rover of 2016 "rear air
conditioning" stands for two values, one with a module of its own and one without. What a configuration says of the car's modules is worked
out by the option's name, the name was read as the first of the two, and a silent module could be said not to be in the car although
it is. Such a name says what both do now, and where they disagree nothing is claimed, as with two settings that disagree. On 10 of the 44
programme-years whose configuration is read such a name decides about a module: about the camera's on six, the transfer case's and the rear
climate's on two each, the parking aid's and the soft top's on one each. None of them is a tester's car (`ADR-0046`, its amendment of this
day).

**A value SDD leaves without words has some in the window**, on a real car too: a number that stands in a name is said as one («26 000 км»,
«30 с», «235/60 R18»), and the driven wheels, the region of the maps and the cooling fan are named. The two bytes of a number are one row,
called what it is: how far and how long the car goes between two services. SDD calls the first a distance recorded on some cars, and beside
«26 000 км» that would have been read as the car's mileage.

**Eight settings are called what they are.** SDD gives 103 settings no name of their own, and the name of their group says what each of them
is; of eight it says something else: the cooling fan stood under "Trailer/towing", the side of the wheel under "Drive type". And a setting
without a heading of its own stands before the groups that have one: after them «Ліве кермо» was read as a part of the tyre pressure.

Counted over the catalogue, 167 pairs of a car's years and an engine whose configuration is read: on 149 something was of another
country, on 137 the alarm lacked a sensor its memory names, on 135 one question was answered two ways in two places, on 73 the two bytes
of one number were of two; 48 were Land Rovers with two driven wheels. None is so now. Every page that opened opens, and 34 modules of 41
answer on the average, as before.

`IMPLEMENTED`, `FIXTURE_TESTED`: the tests of the bench, of the library and of the window, each seen to fail first, and the built window on a
hidden desktop on six cars in three languages. No car was asked anything.
