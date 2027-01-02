# Current State

**As of 2027-01-01.** Where the product is, in one table. What happened and
why, day by day, is in `docs/journal/`. What is ahead — the queue of work
in the owner's order, and his standing decisions — is in `ROADMAP.md`. None
may live only in a chat session.

## How this file is kept

- It stays under 200 lines. A row is edited in place when its state
  changes; nothing is appended here as a story.
- A day's account — what was found, built, decided, released, with its
  numbers — is an entry at the top of `docs/journal/<YYYY-MM>.md`. A
  release's sizes and SHA-256 are part of that entry.
- Other documents cite entries as "`CURRENT_STATE.md`, <date>". Since
  2026-12-05 that means the entry of that date in `docs/journal/`.
- The validation states are independent and not interchangeable:
  `IMPLEMENTED`, `FIXTURE_TESTED`, `HARDWARE_CONFIRMED`, `VEHICLE_CONFIRMED`.
  A row carries the one that was earned, and where. `UNKNOWN` stays
  `UNKNOWN`.
- **A car proves a way or a function, not a model** (the owner, 2026-12-19).
  SDD was made for the whole range: what differs between models is in its
  data, and one code reads that data for all of them. So a line with its
  speed and address width, or a kind of request, that has answered on one
  car is confirmed for every car that goes by it. A fault in what was taken
  from the data is found by counting against SDD, not by a car.

## Where the product stands

- **Released:** 2.2.9 (2027-01-02), a pre-release on the Releases page — unsigned installers of both applications for
  Windows x64, Windows x86 and macOS (universal). New in ProwlOne DX: what set the alarm off, and a session's file opened on another computer; in both applications every
  code by its name in Ukrainian and in Russian, from a new edition of the data. prowlone.com, in three languages, has a private repository of its own since 2027-01-01 and takes each release's facts and pictures.
  The data library is never with it: ProwlOne DX takes it from our server by a
  personal code (`ADR-0050`), and ProwlOne opens a copy issued by name (`ADR-0048`),
  the last made on 2026-12-25. From an older copy 1.2.28 and later do not show the
  packed values: it does not hold where they stand.
- **Stage 1, read-only:** every declared function is built (2026-09-17).
  **Stage 2** (`ADR-0036`): steps 1 and 2 are built, steps 3 and 4 are not
  started. **Stage 3:** declared direction only.
- **ProwlOne DX** (`ADR-0049`) is an application since 2026-12-20, in `main` since 2026-12-25, its unsigned installer
  made since 2026-12-26. It meets the car, names it by its VIN, checks it and shows the overview, the faults, the
  network, the live data, the tests and service, the history of sessions, the mileage by block, the battery and the
  configuration with the blocks' software; since 2.2.2 the search for a cause; since 2.2.4 fourteen pages, with SDD's
  checks of the stop-start system, of the misfires by cylinder and of what the gearbox has learned (`ADR-0055` to
  `ADR-0057`), and the digital model's own; since 2.2.5 the mixture (`ADR-0058`); since 2.2.6 «AdBlue» (`ADR-0059`), and
  the gears of the nine-speed gearbox; since 2.2.7 the record of a crash (`ADR-0060`), and from a code to its own live
  values (`ADR-0061`). Since 2.2.8 the report before buying a car (`ADR-0062`), what a block knows beyond its list
  (`ADR-0064`), and the Professional edition, which every tester's code opens, with every car's sessions (`ADR-0050`); since 2.2.9
  what set the alarm off (`ADR-0065`), and a session's file from another computer. **Since 2026-12-26 it is the
  testers' application** (`ADR-0047`, amended), the third tester's first, by a personal code. It met its first car on
  2027-01-01, the first tester's F-Type, which brought five faults of ours (8, below). A confirmation acts only on the car
  in hand it was given on, the car's number is asked again whenever the link has moved, a clear is offered only on codes
  read since the block's last clear or procedure, and the session's file is saved where the person chooses, for us
  (`ADR-0049`, amended). It takes its data from our own server by a personal code, one model at a time (`ADR-0050`). Since
  2.2.3 no page of it opens before it has what to show, and nothing is read before the engine is known (`DX_LOOK.md`).
- **Cars so far: four.** Three are the first tester's, through a MongoosePro JLR
  on his SDD laptop: a Discovery 4 — L319, MY10, V8NA — in sessions since
  2026-11-14, an F-Type — X152, MY14, V8SC — since 2026-12-16, and an XE —
  X760, MY16, V6SC — once, 2026-12-20, before it was sold. The fourth is
  another tester's Discovery 4 of 2010 with the 2.7 diesel, on Windows' own
  serial driver (2026-12-17, 2026-12-18). None of the later three needed a
  line changed for it.
  The second tester has an L322 of 2012 and an Apple-silicon Mac; by his words (2026-12-11) the car was read
  on 1.2.18 with its medium-speed bus silent. His file is not in yet.
- **The owner's X250 is not a test vehicle** (`G1`, closed by decision).

## What has answered, by way

The modules of the 55 programme-years the library describes, counted by this
product's own core with no engine stated (2026-12-19). The buses of the cars of
2014 and later go by the first two lines.

| Way to a module | Modules | Programme-years | Answered on a car |
| --- | ---: | ---: | --- |
| CAN, pins 6 and 14, 500 kbit/s, 11-bit addresses | 745 | 44 | yes, all four cars |
| CAN, pins 3 and 11, 125 kbit/s, 11-bit addresses | 580 | 37 | yes, all four cars |
| A command to a gateway, then an ordinary read | 218 | 34 | yes, the F-Type, 2026-12-20 |
| CAN, 29-bit addresses, either pair | 64 | 5 | not yet; a Discovery 3 of 2009 has it |
| K-line, DS2 and KWP2000 | 15 | 3 | not yet; an early L322 or an L316 |
| NGI | 12 | 7 | not yet; cars of 2016 and later |
| Not read by this product, or waiting for the engine | 281 | | the older Jaguars' lines |

Kinds of request, the same on every model: read by identifier, once and live,
fault codes, the clear of them, the configuration by blocks and that of 2014 and
later in one answer, and the legislated current data have answered. A routine
run has not: the one started on a car was refused for want of access. Nor have
the other legislated services, which the one engine controller asked for them
left unanswered.

## The table

### Adapter and transport

| Function | State | Where it was earned, and what was not |
| --- | --- | --- |
| Discovery, connect, board identity — Windows' own serial driver | `HARDWARE_CONFIRMED` | The owner's adapter, Windows 11 (F3). On a computer without a single serial port the search was taken for a failure until 2026-12-31; mended, `FIXTURE_TESTED`, no such computer has met it yet. |
| The same on the MongoosePro package's own driver (`ADR-0041`) | `HARDWARE_CONFIRMED` | The first tester's SDD laptop, 2026-11-12; every car session since has run on it. |
| The cable on macOS | `HARDWARE_CONFIRMED` on Apple silicon | A tester's clone cable on macOS 27, found, connected, board-info answered (2026-11-28, by his words). On the owner's Intel Mac the build found the adapter (2026-10-01). No car on a Mac yet. |
| CAN channels on both pairs: open, pins, receive entries, transmit, close (`ADR-0042`, `ADR-0043`) | `VEHICLE_CONFIRMED` | L319 MY10, X152 MY14 (2026-12-16) and X760 MY16 (2026-12-20), HS-CAN and MS-CAN, 11-bit identifiers. Of the amendment of 2026-11-30: decisions 10, 11, 13, 14 confirmed on the car (2026-12-01); decision 12, the recovery, `FIXTURE_TESTED`; decision 15 `FIXTURE_TESTED` — its line is in the silent modules' records of the session of 2026-12-03, and no entry has promoted it; decision 16 (2026-12-15), a read asked once more after its answer broke off, and decision 17 (1.2.20), a lost cable taken up again by itself, confirmed on the X152 (2027-01-01). 29-bit identifiers not exercised. |
| MOST modules by their own address (`ADR-0039`) | `VEHICLE_CONFIRMED` | Four MOST modules of the L319 MY10 answered by it; five were silent there. The way is SDD's own for the L319, L320 and L322 alike (2026-12-19). |
| The modules on NGI of 2016 and later (`ADR-0039`, amended) | `IMPLEMENTED` / `FIXTURE_TESTED` | Twelve modules of seven programme-years, opened as SDD opens them: one read of `0xD100`, a second's pause, ordinary reads (2026-12-19). No car of those years has been read. |
| Voltage at the connector, read from the adapter (`ADR-0030`) | `VEHICLE_CONFIRMED` | 11.7 V against 11.8 V on the tester's meter, 14.78 V with the engine running (2026-11-30). A third tester's adapter does not measure it: 36,264 mV, the last step of its scale, every time (2026-12-17). Since 2026-12-19 that step is no voltage, on any adapter (`OFF_SCALE`), and the key says `— V`: `FIXTURE_TESTED`. Since 2026-12-22 under 9 V there is no battery (`NO_BATTERY`): a real cable in no car read 0 to 7.9 V; ProwlOne's key says `— V`, ProwlOne DX asks the car nothing until a battery is seen: `FIXTURE_TESTED`, and `HARDWARE_CONFIRMED` with that cable in no car. |
| Listen-only capture of a bus | captured on a car | Both pairs of the L319 MY10, 2026-11-14: evidence of bus activity, no identifier attributed to a module. |
| K-line: DS2 and KWP2000 (`ADR-0029`) | `IMPLEMENTED` / `FIXTURE_TESTED` | The adapter's own K-line words answered on the owner's bare adapter; no K-line module has answered. Since 2026-12-19 DS2 runs on pin 8 unless the data says 7, and the fault memory is read in SDD's twelve ways, one to a module; the ABS of the L316 is read by its two blocks of faults, as SDD reads it. Since 2026-12-25 an answer that comes after a pause is heard, where a quiet line behind our own echo ended the listening, and a module that says "wait" is waited for (`ADR-0029`, amended). Needs an early L322 or an L316. |

### Reading — stage 1

| Function | State | Where it was earned, and what was not |
| --- | --- | --- |
| Fault codes of one module (UDS `19 02`, mask `0xAF`) and "Check all modules" | `VEHICLE_CONFIRMED` | 28 of 39 modules of the L319 MY10 on both buses; the codes agree with the tester's Autel code for code (2026-12-01, 2026-12-03). The eleven silent modules are the same in every session and all `optional` on SDD's fitment map. An X152 of MY14: 28 of the 32 asked answered, thirteen codes, no other tool beside them yet (2026-12-16); again on 1.2.26 in 13 s instead of 46, and an X760 of MY16, 23 of 38 in 35 s (2026-12-20). The same X152 on 1.2.27 in 12 s, the same four silent; one module answered "busy, repeat the request", the one such answer in 597, and was not asked again (2026-12-23). Since 2026-12-25 a read is asked again as SDD does it, for up to five seconds (`FIXTURE_TESTED`). A whole bus without an answer is said once and listened to (2026-12-15, `FIXTURE_TESTED`). Since 1.2.20 the detail of the car whose want leaves modules out is asked for above the check, and a check whose cable is gone stops (`FIXTURE_TESTED`). Since 1.2.21 the window and the core take a fifth of the time they took of it, and every read says where its time went (2026-12-17, on the bench). |
| When a code was set: what its module wrote down the first time and the last, and its counters (UDS `19 04`, `19 06`, `ADR-0052`) | `VEHICLE_CONFIRMED` | Built 2026-12-26, released in 2.2.2: ProwlOne DX asks it of every code the check read on a CAN bus, beside the mileage and the battery. The bytes are told by the definitions of the live data, the distance is set against the car's own, the date only where the module's clock was measured on that car. The X152 of MY14 (2027-01-01): 37 questions, 37 answers, eleven codes of five modules with both their times. Counters that cannot go together are shown without a word, where SDD warns. Not asked behind a gateway. |
| From a complaint to its cause: what is wrong with the car, chosen from SDD's list, against the codes the check read, and what SDD would look at first because of it (`ADR-0053`) | `FIXTURE_TESTED` | Built 2026-12-26, released in 2.2.2: ProwlOne DX, the page «Пошук причини»; since 2026-12-27 an advice that ends with a code has the code's possible causes under it. Nothing is asked of a car. The core's answers agree with a second writing of SDD's rules, made apart from it, over 158 programme-years. The names are the library's: the page says that there are none until an edition with them is on the server, which goes with the next version. Whether the first of the list is the cause on a car, no car has said. |
| Fault-code wording and help (the library's text) | `FIXTURE_TESTED` | Shown for the codes the car reported; the text is the library's, not the car's. ProwlOne shows SDD's whole help screen; ProwlOne DX, since 2.2.2, its possible causes, in Ukrainian too (`ADR-0054`), for 3,480 codes: they are in SDD's data mostly up to the model-years of 2013. Since 1.2.20 the help is read when a person opens the code (`ADR-0048`, amended): the first tester's check had stood still over it. Since 1.2.21 the name of a text is not shown as a description, and 381 of the standard's codes have words of our own (`ADR-0034`, amended). Since 2026-12-19 they are looked for under both names SDD gives a module (`ADR-0037`, amended), and a bare number is worded for its own module only. Since 2026-12-28 the screen and the causes are those SDD gives the car's own engine (`ADR-0054`, amended): until then one list in four, nearly all of the engine's module, was not for the car's engine. The data with it are on the server since that day. |
| SDD's own checks that only read, made while their page is open: why the engine does not stop at the lights (`ADR-0055`), which cylinder misfires (`ADR-0056`), whether a clutch of the automatic gearbox is past its limit, with the drive that teaches one, whether a bush of the older six-speed gearbox is worn and whether every gear of the nine-speed one engages (`ADR-0057`), how much fuel the engine adds or takes away (`ADR-0058`), how much of the exhaust fluid is in the tank, with the drive on which the engine tries its catalyst (`ADR-0059`) | `FIXTURE_TESTED` | Built from 2026-12-27 to 2026-12-30 in ProwlOne DX; the first three are in 2.2.4, the older gearbox, the mixture and the misfires of the older petrol engines in 2.2.5, the exhaust fluid and the gears in 2.2.6. What is asked, the limits and the cylinders are SDD's own, one code for every car it has them for; a petrol engine of before 2010, for which SDD has no check of the misfires, says itself which cylinders it counts, at an 11-bit or a 29-bit address; from how many misfires on a cylinder is marked is ours, and so are what the driver is told at each moment of the gearbox's drive and the mixture's second measurement, at 2,000 revs, that the end of the drive for the catalyst is told by the engine's own word on its trials, and that a gear asked for five seconds in vain does not engage; which clutch engages a gear is a public table's. One car has been asked for its misfires (2027-01-01): its engine refused, the conditions not being right, which the page took for having no such counters. No session holds a result of the misfire monitors (service `06`), what a gearbox has learned or what an engine adds to its fuel, and no tester has a car with a tank of the fluid. |
| What one module alone remembers of the car's past: the airbags' of a crash (`ADR-0060`), the body's of what set the alarm off (`ADR-0065`) | `FIXTURE_TESTED` | The crash: built 2026-12-30, released in 2.2.7, in ProwlOne DX, the second view of the page that is called «Пам'ять авто» since 2027-01-01. What is asked and what each byte of the record means are SDD's, five kinds of it for its 25 menus; in the kind that serves most of them the unit of the speed is that of an older edition of the same record, and the side of the hit is told by the rule for such records in the United States, and only where the module's own sensors agree. The digital model writes a hit down in every kind and it is read back alike, through the imitated cable. It needs an edition of the data made since 2026-12-31. No car has been asked: no real record has been seen, and whether the cable keeps up with an answer of 4,092 bytes is not known. The alarm: built 2027-01-01, released in 2.2.9, the third view of the same page and the first line of «Пошук причини» for the complaint of an alarm that goes off for no reason. What is asked and what each cause means are SDD's, for the 33 of its menus that ask by an ordinary read; the digital model is set off for a night and by a bonnet's switch. It needs an edition of the data made since. No car has been asked for it. |
| What the car's modules remember of its past, and the report before buying made of it (`ADR-0062`) | `FIXTURE_TESTED` | Built 2026-12-31, released in 2.2.8: ProwlOne DX, the second paper of the report's window. The car's number in every module, how long ago the codes were cleared, a module's word on a crash, the overheats, the oil, the filter: found by SDD's names for its values in the data as they are, and where no module tells of the clearing the engine is asked once by the standard. The digital model is dressed for a sale, its cluster behind its gearbox and body, and the report says so. It is Professional's, and open to all on the digital model. No car has been asked: how long it takes on one, and what a module says of a crash after a repair, are not known. |
| The car that names itself: its VIN asked at the ten addresses SDD asks (`ADR-0049`) | `VEHICLE_CONFIRMED` | The X152 of MY14, in 2.1 s by the second address, and again after its link was lost (2027-01-01). Through a real adapter with no car (2026-12-22): the ten asks on both lines and in both formats, each taken without an error, 20 s a round. ProwlOne DX alone. 48 of the 54 cars of the list on the bench at once, each under its own programme and year, and one more when its engine is said; the five oldest Jaguars are chosen by hand. |
| Survey, network map, fitment, vehicle picker, VIN decoding | `FIXTURE_TESTED` | The map drew the tester's car as his SDD draws it (2026-11-30); the open last breakpoint worked in the second tester's hands (2026-11-28). Since 2.2.3 a block split by a sign of SDD's our description of a car has no word for is found where every value of the sign says the same; before, in every release, the Discovery 4 of 2014 on with the 3.0 diesel had its engine left out. |
| Live reading of identifiers (`ADR-0022`, `ADR-0044`) | `VEHICLE_CONFIRMED` | The first tester did not find it in three sessions of December; in ProwlOne DX it was found (2027-01-01): four values of the X152's engine, 84 rounds, 532 ms a round, none lost. In ProwlOne "Start" stands over the list since 2026-12-25 and stays in view (`FIXTURE_TESTED`). A Discovery 4 of 2010: 1,435 rounds in 348 s, 242 ms a round, the supply voltage of two modules between 13.50 and 13.75 V; an identifier refused three times is dropped (2026-12-17, 2026-12-18). On the first car the PCM declined the two identifiers the dials had chosen (2026-11-14); the choice was corrected (2026-11-15). Since 2026-12-25 a value that shares its byte with others is read from its own bits: 5,830 of SDD's 15,281 parameters were read from the wrong place in every version before (`F11`, slice 3). `FIXTURE_TESTED`, and the answers in the testers' files, 124 values that can be set against SDD's data, are read as SDD reads them. It takes a library made since: with an older copy such a value is not shown, and says why. Since 2026-12-31 SDD's own live list stands beside the catalogues of its snapshots, and in ProwlOne DX a code leads to the values that go with it; with that edition of the data 125 pressures, 187 currents and 788 numbers that can be below nought are told rightly, which no edition before it did (`ADR-0061`): `FIXTURE_TESTED`, no value of the list asked of a car. Since 2027-01-01 a block is asked at a press, in ProwlOne DX, for what SDD reads of the same block in other cars like this one and does not list for this one (`ADR-0064`): `FIXTURE_TESTED`, no car asked by it. |
| Car configuration file (`ADR-0028`) | `VEHICLE_CONFIRMED` for the read | One read from the tester's car (2026-11-15) was replayed to correct the decoder (2026-11-23); no state was recorded for the read itself. Read from an X152 of MY14 too, the BCM's copy and the gateway's alike (2026-12-16). Since 2026-12-19 read on the cars of 2014 and later too, seventeen programme-years, where one answer holds the whole of it behind a list of its blocks (`ADR-0028`, amended): read so from an X760 of MY16 (2026-12-20), 1,185 values, the 1,165 the BCM holds too alike, and the engine, the year and the gearbox those of the car. |
| Which optional module the car carries, from its configuration (`ADR-0046`) | `FIXTURE_TESTED` | Built 2026-12-06: the configuration read says of every optional module not fitted, fitted or undetermined, in SDD's qualifiers; the check reads the configuration first. Replayed offline on the first tester's L319 MY10 configuration of 2026-11-15: the nine it rules out are nine of his silent modules, the seven it selects answered; the session of 2026-12-10 on the same car said the same. On an X152 of MY14 three of the four silent modules are ruled out and none that answered is (2026-12-16). Whether the nine are truly absent is the tester's to say. Since 2026-12-19 a condition SDD's menu turns round is read as turned round (95 of them on the module items): replayed on the same configuration, the FCDIM, silent in every session of his, is ruled out as well - ten of his eleven silent modules. On an X760 of MY16 fourteen of the fifteen silent modules are ruled out and none that answered is (2026-12-20). Since 2026-12-25 the condition SDD's platform document itself puts on 56 optional modules is read and speaks first: the verdict is SDD's own in 263 of 324 cases, where it was in 159; it needs the library of that day, and changed nothing on the three testers' configurations. |
| Mileage from every module (`ADR-0024`) | `VEHICLE_CONFIRMED` | On the third tester's L319 fifteen modules hold the count he wrote down from his dashboard beside it (2026-12-24). Since that session a module silent to the check is not asked again (`ADR-0024`, decision 14, `FIXTURE_TESTED`): 40 s of his 41 went on such. Read from the first tester's car before (2026-11-15): 20 running totals, eighteen modules on the same count. Since 2026-12-05 the survey sets its readings against the car's own counts (decision 10), tested on that survey's numbers; no session has run it. Since 2026-12-19 the odometer the cluster itself keeps is asked on every car whose cluster declares it, 41 programme-years instead of 23, and an empty store is not taken for a mileage. On the X152 of MY14 26 modules hold one count (2026-12-20); the cluster's own store holds it with its three bytes the other way round, which 1.2.26 took for 14,523,648 km, and is read since by the count the others hold (decision 13). |
| Module passport (`ADR-0027`, `ADR-0033`) | `VEHICLE_CONFIRMED` | The third tester's L319 (2026-12-24): 68 texts of eight modules; of the fifteen numbers JLR's catalogue has a word on fourteen are the very ones it names and one is another. Stopped at 287 of 704 for its length: 323 s of its 333 went on modules already silent to the check, which are passed over since 2026-12-26 (`FIXTURE_TESTED`). |
| Battery read (`ADR-0030`) | `VEHICLE_CONFIRMED` on the gateway module | The X152 of MY14 (2026-12-20): 32 of 54 answered by the GWM, the charge, the current, the temperature, the quiet drain and the counters among them; its BCM refused all nineteen asked of it. **On a car without a battery sensor the numbers are no measurement**: the BCM of the third tester's L319 answered 13 of 19, the same with the engine running and twelve minutes later (90 %, 0 A, 0 days), and its configuration says there is no sensor (2026-12-24). Since 2026-12-26 neither application shows them, and both say why (`FIXTURE_TESTED`). Since 2026-12-15 400 more values have their bytes described, from the modules' own indexes (in the libraries issued that day). Since 2026-12-21 a value carries the name its data give it, a battery type among them, and a new session forgets the last car's read, which it had kept. The connector voltage above is a separate source. |
| Legislated OBD-II (J1979) | `VEHICLE_CONFIRMED` for the current data | Mode 01 of the engine controller of a Discovery 4 diesel: what it supports and the values behind it (2026-12-17). Modes 06 and 09 were left unanswered by the same controller, every time; since 2026-12-19 the window says that the module did not answer, and no longer that the read failed. |
| Session report: saved, printed, kept by the shell as the session goes | `FIXTURE_TESTED` | Every car session arrived as this report. The autosave of 1.2.15 has not yet come back in a tester's file. Since 1.2.20 it is written every ten seconds during a check and at its end. Since 2026-12-15 it also holds the service mode and what was refused. Since 2026-12-19 the document hides the VIN and the serial wherever they stand, tried on 25 recorded sessions, the first print and the first save have the document in them, and the session is counted, and its copy written, after every kind of read. Since 2026-12-26 the record names a module's fault codes and the document prints them, where it gave their number. |
| Report intake (`ADR-0016`) | `FIXTURE_TESTED` | Run on the session of 2026-11-14; the capture manifest of that day was copied into the libraries re-issued on 2026-11-23. |

### Service functions — stage 2 (`ADR-0036`)

| Function | State | Where it was earned, and what was not |
| --- | --- | --- |
| Service mode: off on every start, one consent, one confirmation per operation | `FIXTURE_TESTED` | Used on the car for the clear below. The refusal is in the application core, not in a button. |
| Clear of a module's fault codes — UDS `0x14` | `VEHICLE_CONFIRMED` | Since 2026-12-22 only a read that brought the codes, made on the link to the car the clear goes over, is its ground, and no clear cuts across a routine (`ADR-0036`, amended): `FIXTURE_TESTED`. Since that night it is sent once, over the link of the read the person confirmed it on and never again after a reconnect, one operation on the car at a time, and an unanswered clear is `UNKNOWN` and read again (`ADR-0036`, amended): `FIXTURE_TESTED`. Since 2026-12-25, after 1.2.28, the look after it goes over the same link or is not made, codes read before a clear or a routine are no ground for the next, and a new session waits for a read under way (`ADR-0036`, amended): `FIXTURE_TESTED`. The IPC of the L319 MY10 on `hs-can`, default session, the Autel as witness before and after (2026-12-03). On another Discovery 4 the collective clear: twelve modules on both pairs, fifty codes, all accepted in the default session and empty when read again (2026-12-18). The extended-session retry: `FIXTURE_TESTED`. |
| The same over DS2 and KWP2000 | `IMPLEMENTED` / `FIXTURE_TESTED` | Untried on a car. |
| Routine run: the on-demand self test `0x0202`, and the 23 resets of the reviewed table | `FIXTURE_TESTED` | Since 2026-12-22 (night) the start and every later step go over the link of the read it was confirmed on, once, one operation on the car at a time; an unanswered start is `UNKNOWN`; with nothing read before the run no code after it is called new, and ProwlOne offers a routine only for a module read in this connection (`ADR-0036`, amended). No routine has run on a car in a recorded session: the cluster of the L319 MY10 refused its self test for want of access, `7F 31 33`, in the locked session SDD's own profile names for it (2026-12-20). Since 2026-12-19 (`ADR-0036` amended) each is run as SDD's own data runs it on that car - the session, the byte after the number, the time, whether the results are asked for and how they are judged - and one SDD opens the module's security for is listed with that reason and not run; a self test is listed for the year of the car (`ADR-0032`, amended). Since the second and third amendments of that day a reset is run only where SDD's own menu for the car has an item that runs it and does nothing else, under the conditions the menu sets - the engine and its variant, what SDD's list of cars states, what the car's configuration says once read - and the question before it says when SDD considers it needed and what it has done around it, which is the person's to do. On the 55 programme-years with every engine stated in turn and no configuration read, 266 of 1,662 resets run, 57 wait for the configuration to be read, 19 for the engine's variant, 380 SDD runs only as a step of a larger procedure, 116 are not on its menu, 701 are behind security and 123 have no procedure; 3,215 of 3,472 self tests run. The numbers are counted by a script into `CAPABILITY_MATRIX.md`. Since 2026-12-09 (`ADR-0035` amended) a reset is offered under the module whose document it is, and one of the engine controller's diesel or petrol documents only where the engine is stated and is one the document serves. |
| The modules behind a gateway the data opens with a routine (`0x0300`): part number and fault codes, one module at a time | `VEHICLE_CONFIRMED` | In 1.2.21 (2026-12-17, `ADR-0036` amended). The routine and its order are SDD's own. The X152 of MY14 (2026-12-20): the AAM and the ACM answered through the FCDIM, each with its own part number; for the other four the FCDIM refused, and its own list of the ring, `0x4108`, does not name them. Since that day the list is asked first and what it does not name is not asked (`FIXTURE_TESTED`). Since 2026-12-22 every module goes over the link the run began on, once, and one start at a time (`FIXTURE_TESTED`). The 29-bit layout of the older L319, L320 and L322 is not reached by it. |
| SDD's service procedures told whole, to be read; none is run (`ADR-0051`) | `FIXTURE_TESTED` | Built 2026-12-26, released in 2.2.2: 2,700 of them under 240 names over 44 model-years, by the conditions of SDD's menus, on ProwlOne DX's page of tests and service. Asked for all 54 cars of its list with every engine each had; every procedure of five digital models opened in the built window. That the list is the right one for a car no car has shown. |
| The application steps every run by itself (`run_driver`) | `FIXTURE_TESTED` | Each of the six runs on the bench in the built application, the live read and two self tests with the window minimised (2026-12-05). Not started from the screen's own buttons, no adapter, no car. Since 2026-12-09 the core drives the runs, not the shell (`ADR-0047`); the built application ran a self test to its result on the bench since (2026-12-15). |
| Step 3, actuators (`0x2F`); step 4, adaptations | not built | Each needs its amendment to `ADR-0036` before its code. |
| Waking a module through another (`VIM_CONNECT_01`) | not built, by rule | SDD wakes the VIM through another module whose security it opens first (2026-12-19). This product opens no module's security, and the VIM is the immobilizer's module. |

### Tests, builds, library

| Function | State | Where it was earned, and what was not |
| --- | --- | --- |
| The bench: a virtual vehicle behind a stand-in adapter (`ADR-0020`) | in use | Never evidence about a car. Its adapter is a model; the replay below is what checks the model. Since 2026-12-20 its car names itself, and may be an ordinary one: ProwlOne DX's digital model, with a page of its own from 2.2.4 on. |
| The interface's contract types generated from the core (`ADR-0045`) | in use | 137 types written by `app-contracts`; a test fails while the committed file differs. The commands' names and arguments are still written on both sides. |
| A captured session replayed (`fixtures/captured/`) | in use | The first tester's session of 2026-12-03, 42 exchanges, identity removed, with his consent. It holds the modules' answers and the adapter's counts, not the adapter's bytes. `scripts/session_to_fixture.py` makes the next one. |
| Installers of ProwlOne and of ProwlOne DX, each for Windows x64, Windows x86 and macOS universal | built by CI, unsigned, both applications' since 2026-12-26; ProwlOne DX opened on a Mac for the first time on 2026-12-27, where 2.2.1 got no data and 2.2.2 works, by the owner's words (the next row but one) | The x86 build with a library cut to one model serves a 32-bit Windows 10 laptop (`ADR-0040`). Signing is not being sought (`G2`). |
| The data library: issued by name, signed, expiring (`ADR-0019`) | in use | Opened in the archive it is sent in since 2026-12-20 (`ADR-0048`, amended), released in 1.2.27. Cut and stamped by hand for each tester until 2026-12-26; since then by a code, below. A folder loads whole in about 16 s and holds about 4 GB (45 s before 2026-12-09). One file (`ADR-0048`) is read by the car: 0.7 s and 227 MB at load, about 360 to 480 MB with a car surveyed and its codes described, the same answers as the folder (measured 2026-12-09 on the owner's copy, `FIXTURE_TESTED` in tests). Since 2026-12-21 only the car in hand stays in (`ADR-0048`, amended): ProwlOne DX held 407 to 501 MB through eleven models in turn and 506 MB after all 54, where it had grown to 1,777 MB; a car described again takes about 2 s. The built application runs on one: 258 MB at its highest after a start, against 4.3 GB on the folder (Windows, 2026-12-15). Every copy in use was re-issued as a file with 1.2.19, the first version that reads one; made anew on 2026-12-19 for 1.2.24, whose resets ask the library for SDD's own items and the steps around them; the copies made that day for 1.2.22 and 1.2.23 were never sent, and under 1.2.24 say of every reset that the copy is older. The set exported on 2026-12-25 adds where a packed value stands and the condition an optional module is fitted on, and nothing else; the copies for 1.2.28 are cut from it. The first back from a tester's machine (2026-12-15) was read, and its check was held up by the help of fault codes: 81 s of 310 in one place. Mended in 1.2.20, for the copies already issued too. |
| The data by a code: ProwlOne DX asks our server for a card and for the parts of the library its car needs (`ADR-0050`) | `FIXTURE_TESTED` | Built 2026-12-26. 3.1 MB for one model where the file was 38, and 3 to 4 where it is 46 since the edition of 2.2.2; the same words as the whole file over 58 cars. The built window took its data from the service on the same computer, by a wrong code, a code for one model and one for all, and opened with the service off; the same day from the service on its own address, `cloud.prowlone.com`, by a tester's code, and opened with the internet off. **On macOS 12 no data came in 2.2.1** (the owner's Intel Mac, 2026-12-27): the window gave its request a term by a call that engine has not got, sent nothing and said that the server does not answer. Mended the same day, by a test that failed first, and released in 2.2.2, which has its data on that Mac by his words. Since 2.2.3 a new edition is asked for at every start and opened at once (`ADR-0050`, amended). The released 2.2.1 took the edition of 2.2.2 in silence and opened it at its next start (2026-12-27). Seen at work on a tester's computer since 2027-01-01. |
| The window's content security policy | set, 2026-12-05 | Only the application's own script, stylesheet and font, and the shell's channel; nothing inline; in ProwlOne DX our own server's address too (2026-12-26). Seen holding in the built application on Windows, no violation over a bench session; not seen on a Mac. |
| The look, one for the three applications, with a night and a day (`ADR-0047`) | built, 2026-12-20 | Every word at 4.5 to 1 or more on what it stands on, in both; held by a test. ProwlOne wears it since 1.2.26, ProwlOne DX's page since the same day: both from `apps/look`. Its scroll took five times the processor time of the computer's own, and gives way to it on a small computer and on a slow one (2026-12-20). |
| Interface languages: English, Ukrainian, Russian | built | SDD's own text exists in English and Russian only. |

## Open, and waited for

1. **The first tester's next files:** a fault code's own live values and those of a running engine; what SDD or an Autel says
   of the F-Type's codes; and step 2 of `ADR-0036` on a car - one on-demand self test on a module that grants it, for the
   cluster of the Discovery refused (2026-12-20). Nothing of it is pressed for.
2. **The second tester's file** (L322, 2012, on a Mac): the second car, the
   first car behind a Mac, and why its medium-speed bus was silent - the
   session report and a listen on both pairs. His gearbox's `Clear adaption
   values` is among the reviewed resets.
3. **Step 3 of stage 2**, the actuators: not started; its amendment first.
4. **Not known, and not guessed:** why the pass of 2026-12-03 took 115 s
   against 82 s on 2026-12-01, and some 90 s of the 207 the same car took on
   2026-12-16, which neither the window nor the car accounts for; why the
   adapter answered late while the engine ran on 2026-11-15; the map-converter scale of 404
   parameters; whether SDD's tenth on the ABS's odometer is
   wrong on cars other than the L319 of MY10; whether the battery's four
   charge counters are in 90 A·h, as JLR describes them, or in per cent of
   it, as 34 documents write (`ADR-0030`): one car's battery read decides.
5. **Not yet seen on a car, one look each, on any car that has it:** the ways
   and the requests marked so above; and of the functions that go by a way
   already proved, the battery's own values on a body block.
6. **The third tester's findings of 2026-12-19:** the five faults and a sixth
   found on the way are mended in 1.2.25; his wishes of comfort - a menu, short pages, the VIN filled
   in by itself, a history - are ProwlOne DX's (the owner, the same day). **Of 2026-12-26,** mended the
   same day and released in 2.2.1: the battery of a car without a sensor, the silent modules asked again, the codes not named in ProwlOne's report.

7. **Two lesser findings of the third outside review (2026-12-23) are open:** ProwlOne's own report words an unanswered clear as
   not done, and a model chosen by hand has its first year for the car's. ProwlOne DX tells of such a clear since 2027-01-01.
   The three on the protection of the clear were mended on 2026-12-25; ProwlOne has the core's part of them since 2.2.1.
8. **Five faults of ours from DX's first session with a car (2027-01-01) were mended the same day and released in 2.2.8; no car has been read with them yet:** "not
   now" (`0x22`) is no longer "never", and a code of misfires has a key to their page (`ADR-0056`, amended); the ignition is as
   the car says it is (`ADR-0063`); what is worked out between a car's answers takes a fraction of the time; counters that cannot
   go together are said to be so (`ADR-0052`, amended); the fuel system's state is right, from edition 16 of the data on.

## Where to read more

- `docs/journal/` — the entries, by month; `docs/journal/README.md` says
  what is where and how an entry is added.
- `docs/ROADMAP.md` — scope, standing decisions, the queue of work.
- `docs/CAPABILITY_MATRIX.md` — the measure: every function of SDD's, and how much of it is here.
- `docs/SAFETY_BOUNDARIES.md` — the one safety class of every operation.
- `docs/adr/` — why each architectural decision was taken.
- `docs/TESTER_GUIDE.md` — what a tester does and sends.
